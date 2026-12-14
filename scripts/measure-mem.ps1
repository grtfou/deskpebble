# Memory (and optionally CPU) of DeskPebble on Windows, including its
# WebView2 processes (msedgewebview2.exe), as Task Manager counts them
# ("Memory (private working set)").
#
#   powershell -ExecutionPolicy Bypass -File scripts\measure-mem.ps1
#   powershell -ExecutionPolicy Bypass -File scripts\measure-mem.ps1 -Seconds 60
#
# -Seconds N also measures the average CPU over N seconds (as a share of
# the whole machine, like Task Manager).
param(
    [int]$Seconds = 0,
    [string]$Name = "deskpebble"
)

$all = @(Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, Name)
$root = $all | Where-Object { $_.Name -ieq "$Name.exe" } | Select-Object -First 1
if (-not $root) {
    Write-Error "No running $Name.exe"
    exit 1
}

# The app and everything it started (WebView2 runs as child processes).
$ids = @($root.ProcessId)
do {
    $added = @($all | Where-Object { ($ids -contains $_.ParentProcessId) -and ($ids -notcontains $_.ProcessId) } |
        ForEach-Object { $_.ProcessId })
    $ids += $added
} while ($added.Count -gt 0)

function Get-CpuTimes {
    $times = @{}
    foreach ($p in Get-Process -Id $ids -ErrorAction SilentlyContinue) {
        $times[$p.Id] = $p.TotalProcessorTime.TotalSeconds
    }
    return $times
}

$cpu = @{}
if ($Seconds -gt 0) {
    $before = Get-CpuTimes
    Start-Sleep -Seconds $Seconds
    $after = Get-CpuTimes
    $cores = [Environment]::ProcessorCount
    foreach ($id in $after.Keys) {
        if ($before.ContainsKey($id)) {
            $cpu[$id] = 100.0 * ($after[$id] - $before[$id]) / ($Seconds * $cores)
        }
    }
}

$perf = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process |
    Where-Object { $ids -contains [int]$_.IDProcess })

$rows = foreach ($p in $perf) {
    $id = [int]$p.IDProcess
    $name = ($all | Where-Object { $_.ProcessId -eq $id } | Select-Object -First 1).Name
    [pscustomobject]@{
        PID       = $id
        Process   = $name
        MemoryMB  = [math]::Round($p.WorkingSetPrivate / 1MB, 1)
        'CPU%'    = if ($cpu.ContainsKey($id)) { [math]::Round($cpu[$id], 2) } else { $null }
    }
}

$rows | Sort-Object PID | Format-Table -AutoSize
$total = ($rows | Measure-Object -Property MemoryMB -Sum).Sum
$line = "TOTAL ({0} processes): {1:N1} MB" -f @($rows).Count, $total
if ($Seconds -gt 0) {
    $cpuTotal = ($cpu.Values | Measure-Object -Sum).Sum
    $line += ", CPU {0:N2}% (average over {1} s)" -f $cpuTotal, $Seconds
}
Write-Output $line
