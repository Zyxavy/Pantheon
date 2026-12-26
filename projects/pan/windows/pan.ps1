param(
    [Parameter(Mandatory)][ValidateSet('on','off','toggle','status','status-compact')][string]$Action,
    [Parameter(Mandatory)][string]$Gateway
)
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'Pan'
$runtime = Join-Path $root 'runtime\b13576'
$model = Join-Path $root 'models\Qwen3.5-4B-Q4_K_M.gguf'
$keyFile = Join-Path $root 'private\api.key'
$stateFile = Join-Path $root 'private\server.json'
$log = Join-Path $root 'private\server.log'
$port = 18080

function Get-PanProcess {
    if (!(Test-Path -LiteralPath $stateFile)) { return }
    $state = Get-Content -Raw -LiteralPath $stateFile | ConvertFrom-Json
    $proc = Get-Process -Id $state.id -ErrorAction SilentlyContinue
    if (!$proc) { return }
    # Keep the process handle open across validation and shutdown to avoid PID reuse.
    $null = $proc.Handle
    if ($proc.StartTime.ToFileTimeUtc().ToString() -ne $state.started) { return }
    $info = Get-CimInstance Win32_Process -Filter "ProcessId=$($proc.Id)"
    if (!$info -or !$proc.Path -or
        !$proc.Path.StartsWith("$runtime\", [StringComparison]::OrdinalIgnoreCase) -or
        $proc.ProcessName -ne 'llama-server' -or $info.CommandLine -cne $state.command -or
        !$info.CommandLine.Contains($model) -or !$info.CommandLine.Contains('--alias pan-qwen ')) {
        throw 'Pan could not verify the saved server identity. No process was stopped.'
    }
    [pscustomobject]@{ Process = $proc; Address = $state.address }
}

function Invoke-Pan {
    $owned = Get-PanProcess
    if ($Action -eq 'status') {
        if ($owned) { "Pan is on (PID $($owned.Process.Id), $($owned.Address):$port)." }
        else { 'Pan is off.' }
        return
    }
    if ($Action -eq 'status-compact') {
        if ($owned) { 'Pan: on' } else { 'Pan: off' }
        return
    }
    if ($Action -eq 'off' -or ($Action -eq 'toggle' -and $owned)) {
        if ($owned) {
            $owned.Process.Kill()
            if (!$owned.Process.WaitForExit(10000)) { throw 'Timed out waiting for Pan to exit.' }
        }
        if (Test-Path -LiteralPath $stateFile) { Remove-Item -LiteralPath $stateFile }
        'Pan is off.'
        return
    }
    if ($owned) {
        if ($Gateway -ne $owned.Address) { throw 'The WSL gateway changed. Run pan off, then pan on.' }
        'running'
        return
    }
    $exe = Get-ChildItem -LiteralPath $runtime -Filter 'llama-server.exe' -File -Recurse -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if (!$exe -or !(Test-Path -LiteralPath $model -PathType Leaf) -or
        !(Test-Path -LiteralPath $keyFile -PathType Leaf) -or
        [string]::IsNullOrWhiteSpace([IO.File]::ReadAllText($keyFile))) {
        throw 'Setup incomplete. Install the Windows runtime, Qwen GGUF and private API key as described in section 2 of projects/pan/SPEC.md.'
    }
    $adapter = Get-NetIPAddress -AddressFamily IPv4 | Where-Object {
        $_.InterfaceAlias -like 'vEthernet (WSL*' -and $_.IPAddress -eq $Gateway
    }
    if (!$adapter) { throw 'The WSL gateway does not match a Windows WSL adapter. Check NAT networking.' }
    if (Get-NetTCPConnection -State Listen -LocalPort $port -ErrorAction SilentlyContinue) {
        throw "Port $port is occupied. No other server was stopped."
    }
    $options = @('--model', ('"{0}"' -f $model), '--alias pan-qwen', '--host', $Gateway,
        '--port', $port, '--api-key-file', ('"{0}"' -f $keyFile), '--gpu-layers all',
        '--ctx-size 16384 --parallel 1 --jinja --reasoning off --flash-attn on -ctk q8_0 -ctv q8_0',
        '--cache-prompt --cache-ram 512 --sleep-idle-seconds 600', '--log-file', ('"{0}"' -f $log))
    $mmproj = Join-Path $root 'models\mmproj-Qwen3.5-4B.gguf'
    if (Test-Path -LiteralPath $mmproj -PathType Leaf) {
        $options += @('--mmproj', ('"{0}"' -f $mmproj))
    }
    # Launch independently of WSL's inherited console handles so the command can return.
    $startup = New-CimInstance -ClassName Win32_ProcessStartup -ClientOnly -Property @{ShowWindow=[uint16]0}
    $created = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{
        CommandLine = ('"{0}" {1}' -f $exe.FullName, ($options -join ' '))
        CurrentDirectory = $exe.DirectoryName
        ProcessStartupInformation = $startup
    }
    if ($created.ReturnValue -ne 0) { throw "Windows could not start Pan (code $($created.ReturnValue))." }
    $proc = Get-Process -Id $created.ProcessId -ErrorAction SilentlyContinue
    if (!$proc) { throw "Pan exited during startup. Check $log" }
    try {
        $info = Get-CimInstance Win32_Process -Filter "ProcessId=$($proc.Id)"
        if (!$info.CommandLine -or $proc.HasExited) { throw "Pan exited during startup. Check $log" }
        $state = @{ id = $proc.Id; started = $proc.StartTime.ToFileTimeUtc().ToString()
                    command = $info.CommandLine; address = $Gateway }
        $state | ConvertTo-Json | Set-Content -LiteralPath "$stateFile.tmp" -Encoding UTF8
        Move-Item -LiteralPath "$stateFile.tmp" -Destination $stateFile -Force
    } catch {
        if (!$proc.HasExited) { $proc.Kill() }
        throw
    }
    'started'
}
try { Invoke-Pan } catch { [Console]::Error.WriteLine($_.Exception.Message); exit 1 }
