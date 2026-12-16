$all = Get-CimInstance Win32_Process
$kids = $all | Group-Object ParentProcessId -AsHashTable -AsString

function Tree($roots) {
    $seen = @{}
    $todo = [System.Collections.Queue]::new()
    $roots | ForEach-Object { $todo.Enqueue($_) }
    while ($todo.Count) {
        $p = $todo.Dequeue()
        if ($seen.ContainsKey($p.ProcessId)) { continue }
        $seen[$p.ProcessId] = $p
        if ($kids.ContainsKey("$($p.ProcessId)")) { $kids["$($p.ProcessId)"] | ForEach-Object { $todo.Enqueue($_) } }
    }
    $seen.Values
}

foreach ($app in 'ytm', 'firefox') {
    $roots = $all | Where-Object { $_.Name -eq "$app.exe" -and ($all | Where-Object ProcessId -eq $_.ParentProcessId).Name -ne "$app.exe" }
    if (-not $roots) { '{0,-8} not running' -f $app; continue }
    $ids = (Tree $roots).ProcessId
    $procs = Get-Process -Id $ids -ErrorAction SilentlyContinue
    '{0,-8} {1,3} processes   {2,6:N0} MB in use   {3,6:N0} MB private   {4,7:N0} s CPU' -f $app, $procs.Count,
        (($procs | Measure-Object WorkingSet64 -Sum).Sum / 1MB),
        (($procs | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB),
        ($procs | Measure-Object CPU -Sum).Sum
}
