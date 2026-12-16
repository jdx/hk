Describe 'util gitleaks-commits and kingfisher-commits' {
    # The wrappers for a secret scanner's `scan = "commits"` mode find a scanner
    # installed as a `.cmd` or `.bat` shim, but never one the checkout provides.
    BeforeEach {
        $script:originalLocation = Get-Location
        $script:originalPath = $env:PATH
        $script:binDir = Join-Path $TestDrive ([System.Guid]::NewGuid().ToString())
        New-Item -ItemType Directory -Path $script:binDir | Out-Null
        $repo = Join-Path $TestDrive ([System.Guid]::NewGuid().ToString())
        New-Item -ItemType Directory -Path $repo | Out-Null
        Set-Location $repo
        git init --quiet
        git -c user.name=t -c user.email=t@example.com -c commit.gpgsign=false commit --quiet --allow-empty -m base
    }

    AfterEach {
        $env:PATH = $script:originalPath
        Set-Location $script:originalLocation
    }

    It 'runs a scanner installed as a <extension> shim' -ForEach @(
        @{ extension = 'cmd' }
        @{ extension = 'bat' }
    ) {
        $shim = @'
@echo off
echo scanned %* 1>&2
'@
        Set-Content -Path "$($script:binDir)/hk-scan.$extension" -Value $shim -Encoding ascii
        $env:PATH = "$($script:binDir);$env:PATH"

        $output = (& hk util gitleaks-commits --from-ref HEAD --to-ref HEAD '--' hk-scan 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 0 -Because $output
        $output | Should -Match 'scanned'
        $output | Should -Match ([regex]::Escape('--log-opts='))
    }

    It 'pipes the staged patch to a scanner installed as a cmd shim' {
        $shim = @'
@echo off
findstr /b "+" 1>&2
'@
        Set-Content -Path "$($script:binDir)/hk-scan.cmd" -Value $shim -Encoding ascii
        $env:PATH = "$($script:binDir);$env:PATH"
        Set-Content -Path staged.txt -Value 'staged line' -Encoding ascii
        git add staged.txt

        $output = (& hk util betterleaks-staged '--' hk-scan 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 0 -Because $output
        $output | Should -Match ([regex]::Escape('+staged line'))
    }

    # `.` is the working directory, so the checkout could name itself the scanner.
    It 'does not run <file> from the checkout for <command>' -ForEach @(
        @{ command = 'hk-planted'; file = 'hk-planted.cmd' }
        @{ command = 'hk-planted.cmd'; file = 'hk-planted.cmd' }
        @{ command = 'hk-planted.bat'; file = 'hk-planted.bat' }
    ) {
        Set-Content -Path $file -Value '@echo the checkout ran' -Encoding ascii
        $env:PATH = ".;$env:PATH"

        $output = (& hk util gitleaks-commits --from-ref HEAD --to-ref HEAD '--' $command 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 127 -Because $output
        $output | Should -Match 'command not found'
        $output | Should -Not -Match 'the checkout ran'
    }

    It 'exits 127 when a <command> shim is missing' -ForEach @(
        @{ command = 'hk-no-such-scanner.cmd' }
        @{ command = 'hk-no-such-scanner.bat' }
    ) {
        $output = (& hk util kingfisher-commits --from-ref HEAD --to-ref HEAD '--' $command 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 127 -Because $output
        $output | Should -Match 'command not found'
    }
}
