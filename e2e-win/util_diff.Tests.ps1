Describe 'util format-diff and sarif-diff' {
    # npm installs its tools as `.cmd` shims, which the wrappers have to find
    # by name, as argv steps do.
    BeforeEach {
        $script:originalLocation = Get-Location
        $script:originalPath = $env:PATH
        $testDir = Join-Path $TestDrive ([System.Guid]::NewGuid().ToString())
        New-Item -ItemType Directory -Path $testDir | Out-Null
        Set-Location $testDir
        $script:binDir = New-Item -ItemType Directory -Force -Path "node_modules/.bin"
        $env:PATH = "$($script:binDir.FullName);$env:PATH"
    }

    AfterEach {
        $env:PATH = $script:originalPath
        Set-Location $script:originalLocation
    }

    It 'format-diff runs a formatter installed as a cmd shim' {
        $formatter = @'
import json
import sys
with open('argv.json', 'w') as f:
    json.dump(sys.argv[1:], f)
sys.stdout.buffer.write(sys.stdin.buffer.read().upper())
'@
        Set-Content -Path "node_modules/upper.py" -Value $formatter -Encoding ascii
        $shim = @'
@ECHO off
python "%~dp0\..\upper.py" %*
'@
        Set-Content -Path "$($script:binDir.FullName)/hk-upper.cmd" -Value $shim -Encoding ascii
        # A name cmd.exe would split apart if it were not escaped.
        Set-Content -Path "a & b.txt" -Value "hello" -Encoding ascii

        $output = (& hk util format-diff "a & b.txt" '--' hk-upper '--stdin-filepath' '{}' 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 1 -Because $output
        $output | Should -Match ([regex]::Escape('+HELLO'))
        $argv = @(Get-Content "argv.json" -Raw | ConvertFrom-Json)
        $argv | Should -Be @('--stdin-filepath', 'a & b.txt')
    }

    # cmd.exe echoes a batch file's commands to stdout unless told not to, and
    # only the shims npm writes turn that off themselves.
    It 'format-diff keeps the commands of a shim without echo off out of the output' {
        Set-Content -Path "node_modules/upper.py" -Value 'import sys; sys.stdout.buffer.write(sys.stdin.buffer.read().upper())' -Encoding ascii
        Set-Content -Path "$($script:binDir.FullName)/hk-loud.bat" -Value 'python "%~dp0\..\upper.py"' -Encoding ascii
        Set-Content -Path "a.txt" -Value "hello" -Encoding ascii

        $output = (& hk util format-diff a.txt '--' hk-loud 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 1 -Because $output
        $output | Should -Match ([regex]::Escape('+HELLO'))
        $output | Should -Not -Match ([regex]::Escape('upper.py'))
    }

    It 'format-diff passes on the exit code of a cmd shim that fails' {
        $shim = @'
@ECHO off
echo cannot parse 1>&2
exit /b 3
'@
        Set-Content -Path "$($script:binDir.FullName)/hk-broken.cmd" -Value $shim -Encoding ascii
        Set-Content -Path "a.txt" -Value "hello" -Encoding ascii

        $output = (& hk util format-diff a.txt '--' hk-broken 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 3 -Because $output
        $output | Should -Match 'cannot parse'
    }

    # A batch name that PATH does not have is rejected before anything starts.
    It 'both wrappers name a missing batch tool' {
        Set-Content -Path "a.txt" -Value "hello" -Encoding ascii

        $output = (& hk util format-diff a.txt '--' hk-missing.cmd 2>&1) -join "`n"
        $LASTEXITCODE | Should -Be 1 -Because $output
        $output | Should -Match ([regex]::Escape('hk-missing.cmd: '))

        $output = (& hk util sarif-diff '--' hk-missing.cmd 2>&1) -join "`n"
        $LASTEXITCODE | Should -Be 1 -Because $output
        $output | Should -Match ([regex]::Escape('hk-missing.cmd: '))
    }

    It 'sarif-diff runs a tool installed as a bat shim' {
        $log = '{"runs":[{"results":[{"message":{"text":"shout"},"fixes":[{"artifactChanges":[{"artifactLocation":{"uri":"a.txt"},"replacements":[{"deletedRegion":{"startLine":1},"insertedContent":{"text":"HELLO"}}]}]}]}]}]}'
        Set-Content -Path "node_modules/sarif.json" -Value $log -Encoding ascii
        $shim = @'
type "%~dp0\..\sarif.json"
exit /b 1
'@
        Set-Content -Path "$($script:binDir.FullName)/hk-sarif.bat" -Value $shim -Encoding ascii
        Set-Content -Path "a.txt" -Value "hello" -Encoding ascii

        $output = (& hk util sarif-diff '--' hk-sarif 2>&1) -join "`n"

        $LASTEXITCODE | Should -Be 1 -Because $output
        $output | Should -Match ([regex]::Escape('+HELLO'))
    }
}
