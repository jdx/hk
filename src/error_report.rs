//! Error report rendering for errors that reach the terminal or logs.
//!
//! Source locations and backtraces are useful to hk developers but read like a
//! crash dump to users, so use verbose mode only when debug logging is on.

use jdx_err::{ColorChoice, Mode, Renderer, Report};

pub fn renderer() -> Renderer {
    let mode = if log::log_enabled!(log::Level::Debug) {
        Mode::Verbose
    } else {
        Mode::Friendly
    };
    Renderer::new().mode(mode)
}

pub fn render_plain(report: &Report) -> String {
    let rendered = renderer().color(ColorChoice::Never).render(report);
    rendered
        .strip_prefix("error: ")
        .unwrap_or(&rendered)
        .to_string()
}
