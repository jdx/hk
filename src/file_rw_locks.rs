//! Read/write locks on the files of a hook run.
//!
//! A job takes every lock it needs at once or none of them, so a waiting job
//! holds nothing. Taking locks one file at a time instead lets a waiting job
//! sit on the files it already has: a type checker waiting for one fixer would
//! keep a second fixer, which shares no files with the first, waiting for the
//! type checker, and the three would run one after another.
//!
//! A waiting job starts as soon as no job holding locks conflicts with it.
//! Waiting jobs form a queue, which decides only which of them goes first
//! when a release frees files that several want. A waiting job never holds up
//! a later one: a step over every file, such as a whitespace fixer, would
//! otherwise make each later job that shares any file with it wait for every
//! job ahead of it.
//!
//! No job waits while holding locks, so there is no lock order to follow and
//! no deadlock, as long as a caller releases the locks it holds before asking
//! for more. Take every lock a piece of work needs in one call.
//!
//! A fix run adds one more wait. A step that fixes files announces the files
//! it may still change ([`FileRwLocks::announce_fixer`]), and a job that only
//! checks asks for its locks with [`FileRwLocks::check_locks`]: it starts
//! once no announced fixer is left on any of its files, so it checks what the
//! fixers leave behind. Without that wait a type checker can start in the gap
//! between two fixers of the same files, check content the second is about to
//! rewrite, and keep that fixer waiting for the whole check. The one fixer a
//! job does not wait for is a fixer that itself waits for the job's step;
//! the caller names those.

use std::{
    collections::{HashMap, VecDeque},
    fmt,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tokio::sync::oneshot;

pub struct FileRwLocks {
    table: Arc<Mutex<Table>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Read,
    Write,
}

impl Mode {
    fn for_write(write: bool) -> Self {
        if write { Mode::Write } else { Mode::Read }
    }
}

/// Names one announcement of a fixer step in a lock table.
pub type FixerId = u32;

/// Which announced fixers a job waits for before it starts: `None` for a job
/// that waits for none, otherwise every fixer of its files but the listed
/// ones, which wait for the job's own step.
type AfterFixers = Option<Arc<[FixerId]>>;

struct Table {
    /// Each path's position in `paths` and in the per-file vectors below. A
    /// path keeps its position for the rest of the hook run, unless it is
    /// removed before any step runs.
    ///
    /// A hash map rather than a `BTreeMap`: comparing `Path`s walks their
    /// components, so an ordered lookup costs about ten times as much, and a
    /// step over every file in the repository looks up thousands of paths.
    /// `Path` hashes by component, so `a//b` and `a/b` are one file.
    index: HashMap<PathBuf, usize>,
    paths: Vec<PathBuf>,
    /// The position of every path in `index`, sorted by path when `sorted` is
    /// true.
    order: Vec<usize>,
    sorted: bool,
    /// Jobs holding each file: any number of readers, or one writer.
    readers: Vec<u32>,
    writer: Vec<bool>,
    /// How many write locks on each file have been released. A job that read
    /// a file under a read lock can tell from this whether anything may have
    /// written it since.
    writes: Vec<u64>,
    /// The announced fixer steps that may still change each file.
    fixers: Vec<Vec<FixerId>>,
    next_fixer: FixerId,
    /// Jobs waiting for locks, oldest first. After every change to the table,
    /// each of them conflicts with a job holding locks, or waits for an
    /// announced fixer.
    queue: VecDeque<Waiter>,
    next_id: u64,
}

struct Waiter {
    id: u64,
    mode: Mode,
    after_fixers: AfterFixers,
    files: Arc<[usize]>,
    ready: oneshot::Sender<()>,
}

/// The files an announced fixer step may still change, withdrawn when
/// dropped. See [`FileRwLocks::announce_fixer`].
pub struct FixerFiles {
    id: FixerId,
    table: Arc<Mutex<Table>>,
    /// How many of the step's jobs have yet to finish with each file.
    remaining: Mutex<HashMap<usize, u32>>,
}

impl FixerFiles {
    /// The name a job gives to not wait for this fixer.
    pub fn id(&self) -> FixerId {
        self.id
    }

    /// Replace the announced files with the files of the step's jobs, once
    /// those are known. A file in no job is no longer announced, and a file in
    /// several jobs stays announced until each of them has finished.
    pub fn set_jobs<'a>(&self, jobs: impl IntoIterator<Item = &'a [PathBuf]>) {
        let mut remaining = self.remaining.lock().unwrap();
        let mut table = self.table.lock().unwrap();
        let mut by_job: HashMap<usize, u32> = HashMap::new();
        for files in jobs {
            for &f in table.resolve(files).iter() {
                *by_job.entry(f).or_default() += 1;
            }
        }
        for &f in by_job.keys() {
            if !remaining.contains_key(&f) {
                table.fixers[f].push(self.id);
            }
        }
        for &f in remaining.keys() {
            if !by_job.contains_key(&f) {
                table.withdraw_fixer(f, self.id);
            }
        }
        *remaining = by_job;
        table.wake();
    }

    /// One of the step's jobs has finished with `files`.
    pub fn finish_job(&self, files: &[PathBuf]) {
        let mut remaining = self.remaining.lock().unwrap();
        let mut table = self.table.lock().unwrap();
        for &f in table.resolve(files).iter() {
            if let Some(jobs) = remaining.get_mut(&f) {
                *jobs -= 1;
                if *jobs == 0 {
                    remaining.remove(&f);
                    table.withdraw_fixer(f, self.id);
                }
            }
        }
        table.wake();
    }

    /// The step has finished: nothing is announced any more.
    pub fn finish(&self) {
        let mut remaining = self.remaining.lock().unwrap();
        if remaining.is_empty() {
            return;
        }
        let mut table = self.table.lock().unwrap();
        for (f, _) in remaining.drain() {
            table.withdraw_fixer(f, self.id);
        }
        table.wake();
    }
}

impl Drop for FixerFiles {
    fn drop(&mut self) {
        self.finish();
    }
}

/// Locks held on a set of files, released when dropped.
#[derive(Default)]
pub struct Flocks {
    held: Option<Held>,
}

struct Held {
    table: Arc<Mutex<Table>>,
    mode: Mode,
    files: Arc<[usize]>,
}

impl Flocks {
    /// Whether these are write locks. False when no locks are held.
    pub fn is_write(&self) -> bool {
        self.held
            .as_ref()
            .is_some_and(|held| held.mode == Mode::Write)
    }
}

impl fmt::Debug for Flocks {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.held {
            Some(held) => write!(f, "Flocks({:?}, {} files)", held.mode, held.files.len()),
            None => write!(f, "Flocks(none)"),
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut table = self.table.lock().unwrap();
        table.release(&self.files, self.mode);
        table.wake();
    }
}

/// A queued request, from the waiting task's side. If the task is cancelled,
/// dropping this takes the request out of the queue, or releases the locks if
/// they were granted in the meantime.
struct Wait {
    table: Arc<Mutex<Table>>,
    id: u64,
    mode: Mode,
    files: Arc<[usize]>,
    granted: bool,
}

impl Wait {
    fn into_flocks(mut self) -> Flocks {
        self.granted = true;
        Flocks {
            held: Some(Held {
                table: self.table.clone(),
                mode: self.mode,
                files: self.files.clone(),
            }),
        }
    }
}

impl Drop for Wait {
    fn drop(&mut self) {
        if self.granted {
            return;
        }
        let mut table = self.table.lock().unwrap();
        if let Some(pos) = table.queue.iter().position(|w| w.id == self.id) {
            table.queue.remove(pos);
        } else {
            table.release(&self.files, self.mode);
            table.wake();
        }
    }
}

impl FileRwLocks {
    pub fn new(files: impl IntoIterator<Item = PathBuf>) -> Self {
        let mut table = Table {
            index: HashMap::new(),
            paths: Vec::new(),
            order: Vec::new(),
            sorted: true,
            readers: Vec::new(),
            writer: Vec::new(),
            writes: Vec::new(),
            fixers: Vec::new(),
            next_fixer: 0,
            queue: VecDeque::new(),
            next_id: 0,
        };
        for file in files {
            table.position(&file);
        }
        Self {
            table: Arc::new(Mutex::new(table)),
        }
    }

    /// Every path known to this run, sorted.
    pub fn files(&self) -> Vec<PathBuf> {
        let mut table = self.table.lock().unwrap();
        let table = &mut *table;
        if !table.sorted {
            let paths = &table.paths;
            table
                .order
                .sort_unstable_by(|&a, &b| paths[a].cmp(&paths[b]));
            table.sorted = true;
        }
        table
            .order
            .iter()
            .map(|&i| table.paths[i].clone())
            .collect()
    }

    pub fn add_files(&self, files: &[PathBuf]) {
        let mut table = self.table.lock().unwrap();
        for file in files {
            table.position(file);
        }
    }

    /// Forgets `files`. Only for use before any step runs: afterwards a job
    /// may hold or wait for one of their locks.
    pub fn remove_files(&self, files: &[PathBuf]) {
        let mut table = self.table.lock().unwrap();
        let mut removed = false;
        for file in files {
            removed |= table.index.remove(file).is_some();
        }
        if removed {
            // A removed path keeps its unused position; added again, it gets a
            // new one.
            let Table {
                index,
                paths,
                order,
                ..
            } = &mut *table;
            order.retain(|&i| index.get(&paths[i]) == Some(&i));
        }
    }

    /// How many write locks on each of `files` have been released so far.
    ///
    /// Taken while holding read locks on `files`, the counts cannot change
    /// until those are released. Comparing them with the counts taken after
    /// later locking the files again tells whether a writer held any of them
    /// in between.
    pub fn write_counts(&self, files: &[PathBuf]) -> Vec<u64> {
        let mut table = self.table.lock().unwrap();
        files
            .iter()
            .map(|file| {
                let i = table.position(file);
                table.writes[i]
            })
            .collect()
    }

    /// Take read locks on `files` if no writer holds any of them, without
    /// waiting.
    pub fn try_read(&self, files: &[PathBuf]) -> Option<Flocks> {
        self.try_lock(files, Mode::Read, None)
    }

    /// Take write locks on `files` if nothing holds any of them, without
    /// waiting.
    pub fn try_write(&self, files: &[PathBuf]) -> Option<Flocks> {
        self.try_lock(files, Mode::Write, None)
    }

    /// Acquire read locks on `files`, waiting for any writers to finish.
    pub async fn read_locks(&self, files: &[PathBuf]) -> Flocks {
        self.lock(files, Mode::Read, None).await
    }

    /// Acquire write locks on `files`, waiting for any readers or writers to
    /// finish.
    pub async fn write_locks(&self, files: &[PathBuf]) -> Flocks {
        self.lock(files, Mode::Write, None).await
    }

    /// Announce that a fixer step may change `files`, until the returned
    /// value is dropped. Jobs asking for [`Self::check_locks`] on any of them
    /// wait for that.
    ///
    /// A job whose step the fixer waits for, as when the fixer `depends` on
    /// it, must not wait for the fixer in turn: it passes the fixer's
    /// [`FixerFiles::id`] to [`Self::check_locks`].
    pub fn announce_fixer(&self, files: &[PathBuf]) -> FixerFiles {
        let mut table = self.table.lock().unwrap();
        let files = table.resolve(files);
        let id = table.next_fixer;
        table.next_fixer += 1;
        let mut remaining = HashMap::with_capacity(files.len());
        for &f in files.iter() {
            table.fixers[f].push(id);
            remaining.insert(f, 1);
        }
        FixerFiles {
            id,
            table: self.table.clone(),
            remaining: Mutex::new(remaining),
        }
    }

    /// Take locks for a job that only checks `files` in a fix run, if nothing
    /// holds a conflicting lock and no announced fixer may still change one
    /// of them, without waiting. `write` asks for write locks, for a check
    /// that writes a cache. The fixers in `not_awaited` are not waited for.
    pub fn try_check(
        &self,
        files: &[PathBuf],
        write: bool,
        not_awaited: &Arc<[FixerId]>,
    ) -> Option<Flocks> {
        self.try_lock(files, Mode::for_write(write), Some(not_awaited.clone()))
    }

    /// Acquire locks for a job that only checks `files` in a fix run, waiting
    /// for conflicting jobs and for every announced fixer of the files to
    /// finish, except those in `not_awaited`.
    pub async fn check_locks(
        &self,
        files: &[PathBuf],
        write: bool,
        not_awaited: &Arc<[FixerId]>,
    ) -> Flocks {
        self.lock(files, Mode::for_write(write), Some(not_awaited.clone()))
            .await
    }

    fn try_lock(&self, files: &[PathBuf], mode: Mode, after_fixers: AfterFixers) -> Option<Flocks> {
        let mut table = self.table.lock().unwrap();
        let files = table.resolve(files);
        self.start(&mut table, files, mode, after_fixers.as_deref())
            .ok()
    }

    async fn lock(&self, files: &[PathBuf], mode: Mode, after_fixers: AfterFixers) -> Flocks {
        let (wait, ready) = {
            let mut table = self.table.lock().unwrap();
            let files = table.resolve(files);
            let files = match self.start(&mut table, files, mode, after_fixers.as_deref()) {
                Ok(flocks) => return flocks,
                Err(files) => files,
            };
            debug!(
                "failed to get {} locks, waiting",
                match mode {
                    Mode::Read => "read",
                    Mode::Write => "write",
                }
            );
            // Only a release can let this job start, and it wakes the queue.
            let (ready, ready_rx) = oneshot::channel();
            let id = table.enqueue(files.clone(), mode, after_fixers, ready);
            let wait = Wait {
                table: self.table.clone(),
                id,
                mode,
                files,
                granted: false,
            };
            (wait, ready_rx)
        };
        // A waiter leaves the queue only by being granted, which sends, or in
        // `Wait::drop`, so the sender cannot be dropped unsent.
        ready.await.expect("file lock request dropped");
        wait.into_flocks()
    }

    /// Take the locks if no job holding locks conflicts and, with
    /// `after_fixers`, no announced fixer is left on the files.
    fn start(
        &self,
        table: &mut Table,
        files: Arc<[usize]>,
        mode: Mode,
        after_fixers: Option<&[FixerId]>,
    ) -> Result<Flocks, Arc<[usize]>> {
        if !table.can_start(&files, mode, after_fixers) {
            return Err(files);
        }
        table.hold(&files, mode);
        Ok(Flocks {
            held: Some(Held {
                table: self.table.clone(),
                mode,
                files,
            }),
        })
    }
}

impl Table {
    fn position(&mut self, file: &PathBuf) -> usize {
        if let Some(&i) = self.index.get(file) {
            return i;
        }
        let i = self.paths.len();
        if self.sorted
            && let Some(&last) = self.order.last()
            && self.paths[last] >= *file
        {
            self.sorted = false;
        }
        self.index.insert(file.clone(), i);
        self.paths.push(file.clone());
        self.order.push(i);
        self.readers.push(0);
        self.writer.push(false);
        self.writes.push(0);
        self.fixers.push(Vec::new());
        i
    }

    /// Positions of `files` without duplicates: a job writing one file twice
    /// would conflict with itself.
    fn resolve(&mut self, files: &[PathBuf]) -> Arc<[usize]> {
        let mut positions = files.iter().map(|f| self.position(f)).collect::<Vec<_>>();
        if !positions.is_sorted_by(|a, b| a < b) {
            positions.sort_unstable();
            positions.dedup();
        }
        positions.into()
    }

    /// `fixer` may no longer change file `f`.
    fn withdraw_fixer(&mut self, f: usize, fixer: FixerId) {
        self.fixers[f].retain(|&id| id != fixer);
    }

    /// Whether nothing holds a lock that conflicts with this request and,
    /// with `after_fixers`, no announced fixer it waits for may still change
    /// its files.
    fn can_start(&self, files: &[usize], mode: Mode, after_fixers: Option<&[FixerId]>) -> bool {
        if let Some(not_awaited) = after_fixers
            && files
                .iter()
                .any(|&f| self.fixers[f].iter().any(|id| !not_awaited.contains(id)))
        {
            return false;
        }
        match mode {
            Mode::Read => files.iter().all(|&f| !self.writer[f]),
            Mode::Write => files
                .iter()
                .all(|&f| !self.writer[f] && self.readers[f] == 0),
        }
    }

    fn hold(&mut self, files: &[usize], mode: Mode) {
        for &f in files {
            match mode {
                Mode::Read => self.readers[f] += 1,
                Mode::Write => self.writer[f] = true,
            }
        }
    }

    fn release(&mut self, files: &[usize], mode: Mode) {
        for &f in files {
            match mode {
                Mode::Read => self.readers[f] -= 1,
                Mode::Write => {
                    self.writer[f] = false;
                    self.writes[f] += 1;
                }
            }
        }
    }

    fn enqueue(
        &mut self,
        files: Arc<[usize]>,
        mode: Mode,
        after_fixers: AfterFixers,
        ready: oneshot::Sender<()>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.queue.push_back(Waiter {
            id,
            mode,
            after_fixers,
            files,
            ready,
        });
        id
    }

    /// Start, in queue order, every waiting job that conflicts with no holder,
    /// including the jobs this starts, and waits for no announced fixer.
    fn wake(&mut self) {
        let mut i = 0;
        while i < self.queue.len() {
            let waiter = &self.queue[i];
            if self.can_start(&waiter.files, waiter.mode, waiter.after_fixers.as_deref()) {
                let waiter = self.queue.remove(i).unwrap();
                self.hold(&waiter.files, waiter.mode);
                // The receiver lives until `Wait::drop` has taken the request
                // out of the queue, so this cannot fail.
                let _ = waiter.ready.send(());
            } else {
                i += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::task::JoinHandle;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    /// Let spawned tasks on this single-threaded runtime run until they wait.
    async fn settle() {
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
    }

    async fn spawn_lock(
        locks: &Arc<FileRwLocks>,
        mode: Mode,
        files: &[&str],
    ) -> JoinHandle<Flocks> {
        let locks = locks.clone();
        let files = paths(files);
        let handle = tokio::spawn(async move { locks.lock(&files, mode, None).await });
        settle().await;
        handle
    }

    #[tokio::test]
    async fn write_counts_change_only_when_a_writer_releases() {
        let locks = FileRwLocks::new(paths(&["a", "b"]));
        let before = locks.write_counts(&paths(&["a", "b"]));
        drop(locks.read_locks(&paths(&["a", "b"])).await);
        assert_eq!(locks.write_counts(&paths(&["a", "b"])), before);
        let write = locks.write_locks(&paths(&["a"])).await;
        assert_eq!(locks.write_counts(&paths(&["a", "b"])), before);
        drop(write);
        assert_eq!(
            locks.write_counts(&paths(&["a", "b"])),
            vec![before[0] + 1, before[1]]
        );
    }

    #[test]
    fn files_are_sorted_after_additions() {
        let locks = FileRwLocks::new(paths(&["b", "d"]));
        locks.add_files(&paths(&["c", "a", "d"]));
        assert_eq!(locks.files(), paths(&["a", "b", "c", "d"]));
        locks.add_files(&paths(&["e"]));
        assert_eq!(locks.files(), paths(&["a", "b", "c", "d", "e"]));
    }

    #[test]
    fn removed_files_can_be_added_again() {
        let locks = FileRwLocks::new(paths(&["b", "a", "c"]));
        locks.remove_files(&paths(&["b", "missing"]));
        assert_eq!(locks.files(), paths(&["a", "c"]));
        locks.add_files(&paths(&["b"]));
        assert_eq!(locks.files(), paths(&["a", "b", "c"]));
    }

    #[test]
    fn duplicate_paths_are_one_lock() {
        let locks = FileRwLocks::new(paths(&["a/b"]));
        // Writing `b` or `a/b` twice would conflict with itself.
        assert!(
            locks
                .try_write(&paths(&["b", "a//b", "b", "a/b"]))
                .is_some()
        );
        assert_eq!(locks.files(), paths(&["a/b", "b"]));
    }

    #[test]
    fn writer_excludes_readers_and_writers() {
        let locks = FileRwLocks::new(paths(&["a", "b"]));
        let write = locks.try_write(&paths(&["b"])).unwrap();
        assert!(locks.try_read(&paths(&["a", "b"])).is_none());
        assert!(locks.try_write(&paths(&["b"])).is_none());
        // A failed attempt takes nothing, so `a` is still free.
        assert!(locks.try_write(&paths(&["a"])).is_some());
        drop(write);
        let read = locks.try_read(&paths(&["a", "b"])).unwrap();
        assert!(locks.try_read(&paths(&["b"])).is_some());
        assert!(locks.try_write(&paths(&["b"])).is_none());
        drop(read);
        assert!(locks.try_write(&paths(&["a", "b", "new"])).is_some());
        assert_eq!(locks.files(), paths(&["a", "b", "new"]));
    }

    #[tokio::test]
    async fn waiting_writer_gets_locks_when_released() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b"])));
        let read = locks.try_read(&paths(&["b"])).unwrap();
        let writer = spawn_lock(&locks, Mode::Write, &["b", "a"]).await;
        assert!(!writer.is_finished());
        // The waiting writer holds nothing.
        assert!(!locks.table.lock().unwrap().writer[0]);
        drop(read);
        drop(writer.await.unwrap());
        assert!(locks.try_write(&paths(&["a", "b"])).is_some());
    }

    /// The case that serialized prettier, tsc and prettier again: a fixer `e`
    /// holds `p`, `q` and `r`; two batches of another fixer wait for `r` and
    /// for `p` and `q`; a type checker waits to read `q` and `r`. When `e`
    /// finishes, both batches run together and the checker waits for them.
    /// Taking locks one file at a time, the checker would take `q` while it
    /// waited for `r`, and the second batch would wait for the checker.
    #[tokio::test]
    async fn waiting_reader_does_not_hold_back_writers() {
        let locks = Arc::new(FileRwLocks::new(paths(&["p", "q", "r"])));
        let e = locks.try_write(&paths(&["p", "q", "r"])).unwrap();
        let batch1 = spawn_lock(&locks, Mode::Write, &["r"]).await;
        let batch2 = spawn_lock(&locks, Mode::Write, &["p", "q"]).await;
        let checker = spawn_lock(&locks, Mode::Read, &["q", "r"]).await;
        drop(e);
        settle().await;
        assert!(batch1.is_finished());
        assert!(batch2.is_finished());
        assert!(!checker.is_finished());
        drop(batch1.await.unwrap());
        settle().await;
        assert!(!checker.is_finished());
        drop(batch2.await.unwrap());
        drop(checker.await.unwrap());
    }

    /// A waiting job holds up no one: a writer of every file waits for a
    /// writer of one, and meanwhile jobs using the other files start.
    #[tokio::test]
    async fn waiting_job_does_not_block_later_ones() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b", "c"])));
        let a = locks.try_write(&paths(&["a"])).unwrap();
        let all = spawn_lock(&locks, Mode::Write, &["a", "b", "c"]).await;
        let b = locks.try_write(&paths(&["b"])).unwrap();
        let c = spawn_lock(&locks, Mode::Read, &["c"]).await;
        assert!(c.is_finished());
        drop(a);
        settle().await;
        assert!(!all.is_finished());
        drop(b);
        settle().await;
        assert!(!all.is_finished());
        drop(c.await.unwrap());
        drop(all.await.unwrap());
    }

    /// When a release frees files that several waiting jobs want, the one
    /// that asked first starts.
    #[tokio::test]
    async fn first_waiter_goes_first() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a"])));
        let a = locks.try_write(&paths(&["a"])).unwrap();
        let writer = spawn_lock(&locks, Mode::Write, &["a"]).await;
        let reader = spawn_lock(&locks, Mode::Read, &["a"]).await;
        drop(a);
        settle().await;
        assert!(writer.is_finished());
        assert!(!reader.is_finished());
        drop(writer.await.unwrap());
        drop(reader.await.unwrap());
    }

    /// Readers queued behind a writer start together once it finishes.
    #[tokio::test]
    async fn queued_readers_share() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a"])));
        let write = locks.try_write(&paths(&["a"])).unwrap();
        let first = spawn_lock(&locks, Mode::Read, &["a"]).await;
        let second = spawn_lock(&locks, Mode::Read, &["a"]).await;
        drop(write);
        settle().await;
        assert!(first.is_finished());
        assert!(second.is_finished());
    }

    /// A cancelled request leaves the queue, so no release grants it.
    #[tokio::test]
    async fn cancelled_request_leaves_queue() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b"])));
        let a = locks.try_write(&paths(&["a"])).unwrap();
        let writer = spawn_lock(&locks, Mode::Write, &["a", "b"]).await;
        writer.abort();
        assert!(writer.await.unwrap_err().is_cancelled());
        assert!(locks.table.lock().unwrap().queue.is_empty());
        drop(a);
        assert!(locks.try_write(&paths(&["a", "b"])).is_some());
    }

    /// A request cancelled after being granted, before its task saw the
    /// grant, releases its locks.
    #[tokio::test]
    async fn cancelled_after_grant_releases() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a"])));
        let a = locks.try_write(&paths(&["a"])).unwrap();
        let writer = spawn_lock(&locks, Mode::Write, &["a"]).await;
        // Granted to the waiting task, which has not run since.
        drop(a);
        assert!(locks.try_read(&paths(&["a"])).is_none());
        writer.abort();
        assert!(writer.await.unwrap_err().is_cancelled());
        assert!(locks.try_write(&paths(&["a"])).is_some());
    }

    /// Locks for a check of `files` that waits for every announced fixer, if
    /// it can start now.
    fn try_check(locks: &FileRwLocks, files: &[&str], write: bool) -> Option<Flocks> {
        locks.try_check(&paths(files), write, &Arc::from([]))
    }

    async fn spawn_check(locks: &Arc<FileRwLocks>, files: &[&str]) -> JoinHandle<Flocks> {
        let locks = locks.clone();
        let files = paths(files);
        let handle =
            tokio::spawn(async move { locks.check_locks(&files, false, &Arc::from([])).await });
        settle().await;
        handle
    }

    #[tokio::test]
    async fn check_waits_for_an_announced_fixer_holding_no_locks() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b"])));
        let fixer = locks.announce_fixer(&paths(&["a"]));
        // Nothing holds a lock on `a`, but the fixer has yet to run.
        assert!(try_check(&locks, &["a"], false).is_none());
        assert!(try_check(&locks, &["a"], true).is_none());
        // Other files, and jobs that are not checks, are not held up.
        assert!(try_check(&locks, &["b"], true).is_some());
        assert!(locks.try_write(&paths(&["a"])).is_some());
        let check = spawn_check(&locks, &["a", "b"]).await;
        assert!(!check.is_finished());
        drop(fixer);
        settle().await;
        assert!(check.is_finished());
    }

    #[tokio::test]
    async fn check_waits_for_every_fixer_of_its_files() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b"])));
        let first = locks.announce_fixer(&paths(&["a"]));
        let second = locks.announce_fixer(&paths(&["a", "b"]));
        let check = spawn_check(&locks, &["a"]).await;
        first.finish();
        settle().await;
        assert!(!check.is_finished());
        second.finish();
        settle().await;
        assert!(check.is_finished());
    }

    #[tokio::test]
    async fn waiting_check_does_not_hold_back_fixers() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a"])));
        let fixer = locks.announce_fixer(&paths(&["a"]));
        let check = spawn_check(&locks, &["a"]).await;
        // The check is queued first, yet both fixer jobs run before it.
        let write = locks.try_write(&paths(&["a"])).unwrap();
        drop(write);
        settle().await;
        assert!(!check.is_finished());
        drop(locks.try_write(&paths(&["a"])).unwrap());
        drop(fixer);
        settle().await;
        assert!(check.is_finished());
    }

    #[tokio::test]
    async fn fixer_files_follow_its_jobs() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b", "c"])));
        let fixer = locks.announce_fixer(&paths(&["a", "b", "c"]));
        // Two jobs share `b`; no job has `c`.
        let jobs = [paths(&["a", "b"]), paths(&["b"])];
        fixer.set_jobs(jobs.iter().map(Vec::as_slice));
        assert!(try_check(&locks, &["c"], false).is_some());
        assert!(try_check(&locks, &["a"], false).is_none());
        fixer.finish_job(&jobs[0]);
        assert!(try_check(&locks, &["a"], false).is_some());
        assert!(try_check(&locks, &["b"], false).is_none());
        fixer.finish_job(&jobs[1]);
        assert!(try_check(&locks, &["b"], false).is_some());
    }

    #[tokio::test]
    async fn fixer_jobs_can_name_files_it_did_not_announce() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b"])));
        let fixer = locks.announce_fixer(&[]);
        let jobs = [paths(&["a"])];
        fixer.set_jobs(jobs.iter().map(Vec::as_slice));
        assert!(try_check(&locks, &["a"], false).is_none());
        assert!(try_check(&locks, &["b"], false).is_some());
        drop(fixer);
        assert!(try_check(&locks, &["a"], false).is_some());
    }

    #[tokio::test]
    async fn check_skips_the_fixers_that_wait_for_it() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a", "b"])));
        let behind = locks.announce_fixer(&paths(&["a", "b"]));
        let other = locks.announce_fixer(&paths(&["b"]));
        let not_awaited: Arc<[FixerId]> = Arc::from([behind.id()]);
        // `behind` waits for this check, so only `other` holds it up.
        assert!(
            locks
                .try_check(&paths(&["a"]), false, &not_awaited)
                .is_some()
        );
        assert!(
            locks
                .try_check(&paths(&["b"]), false, &not_awaited)
                .is_none()
        );
        // A check that `behind` does not wait for still waits for it.
        assert!(try_check(&locks, &["a"], false).is_none());
        let check = {
            let (locks, not_awaited) = (locks.clone(), not_awaited.clone());
            tokio::spawn(
                async move { locks.check_locks(&paths(&["b"]), false, &not_awaited).await },
            )
        };
        settle().await;
        assert!(!check.is_finished());
        drop(other);
        settle().await;
        assert!(check.is_finished());
        drop(behind);
    }

    #[tokio::test]
    async fn check_still_waits_for_a_conflicting_lock() {
        let locks = Arc::new(FileRwLocks::new(paths(&["a"])));
        let write = locks.try_write(&paths(&["a"])).unwrap();
        let check = spawn_check(&locks, &["a"]).await;
        assert!(!check.is_finished());
        drop(write);
        settle().await;
        assert!(check.is_finished());
    }
}
