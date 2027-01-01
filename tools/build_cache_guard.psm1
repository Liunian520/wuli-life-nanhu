# Windows, PowerShell 7+. Read-only diagnostic; never starts/stops builds,
# creates/deletes cache files, or changes the caller's environment.
Set-StrictMode -Version Latest

function Get-FullLocalPath {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path) -or -not [IO.Path]::IsPathFullyQualified($Path)) {
        throw 'absolute-local-path-required'
    }
    $parts=$Path.Replace('/','\').Split('\',[StringSplitOptions]::RemoveEmptyEntries)
    foreach($part in $parts | Select-Object -Skip 1){
        if($part -eq '..' -or $part -eq '.'){throw 'parent-segment-not-allowed'}
        if($part.EndsWith('.') -or $part.EndsWith(' ') -or $part.IndexOfAny([IO.Path]::GetInvalidFileNameChars()) -ge 0 -or
            $part -match '^(?i:CON|PRN|AUX|NUL|COM[0-9]|LPT[0-9]|CONIN\$|CONOUT\$)(?:\.|$)'){
            throw 'ambiguous-path-component'
        }
    }
    $full = [IO.Path]::GetFullPath($Path).Replace('/', '\')
    if ($full -notmatch '^[A-Za-z]:\\' -or $full.Substring(2).Contains(':')) {
        throw 'absolute-local-path-required'
    }
    return $full.TrimEnd([char[]]@('\','/'))
}

function Test-WithinPath {
    param([string]$Parent,[string]$Child,[switch]$IncludeSelf)
    if ($IncludeSelf -and [string]::Equals($Parent,$Child,[StringComparison]::Ordinal)) {
        return $true
    }
    return $Child.StartsWith($Parent + '\',[StringComparison]::Ordinal)
}

function Get-SafeDirectory {
    param([string]$Path)
    $full = Get-FullLocalPath $Path
    # An explicitly scoped directory must not be a whole volume.
    if ($full -match '^[A-Za-z]:$') { throw 'volume-root-not-allowed' }
    # Walk from the volume one component at a time. A junction/symlink
    # is rejected before any descendant is resolved or enumerated.
    $volume=[IO.Path]::GetPathRoot($full)
    $current=$volume
    foreach($part in $full.Substring($volume.Length).Split('\',[StringSplitOptions]::RemoveEmptyEntries)){
        $current=Join-Path $current $part
        $item=Get-Item -LiteralPath $current -Force -ErrorAction Stop
        if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw 'reparse-point-not-allowed'}
        if(-not $item.PSIsContainer){throw 'directory-required'}
    }
    return (Get-FullLocalPath $item.FullName)
}

function Get-SafeFile {
    param([string]$Path)
    $full = Get-FullLocalPath $Path
    $parent=Get-SafeDirectory ([IO.Path]::GetDirectoryName($full))
    $item=Get-Item -LiteralPath (Join-Path $parent ([IO.Path]::GetFileName($full))) -Force -ErrorAction Stop
    if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
        throw 'regular-file-required'
    }
    return $item
}

function Get-RepositoryState {
    param([string]$Repo)
    # Git environment redirects could otherwise inspect a different repository.
    # Never output their values; fail closed rather than overriding them.
    # Only these benign variables are allowed (the CLI disables paging and
    # optional locks and never uses remote credentials). Unknown redirects,
    # config overrides and trace-to-file variables are not followed.
    $safeGitEnvironment=@('GIT_PAGER','GIT_TERMINAL_PROMPT','GIT_OPTIONAL_LOCKS')
    foreach($name in [Environment]::GetEnvironmentVariables().Keys){
        if(([string]$name) -like 'GIT_*' -and $name -notin $safeGitEnvironment){throw 'git-environment-override'}
    }
    $toml = Get-SafeFile (Join-Path $Repo 'Cargo.toml')
    if (-not (Test-WithinPath $Repo $toml.FullName)) { throw 'repository-boundary-invalid' }
    $top = @(& git --no-pager --no-optional-locks -C $Repo -c core.fsmonitor=false -c core.untrackedCache=false -c trace2.normalTarget=0 -c trace2.eventTarget=0 -c trace2.perfTarget=0 rev-parse --show-toplevel 2>$null)
    if ($LASTEXITCODE -ne 0 -or $top.Count -ne 1) { throw 'git-repository-required' }
    $resolved = Get-SafeDirectory ([string]$top[0])
    if (-not [string]::Equals($resolved,$Repo,[StringComparison]::Ordinal)) {
        throw 'repository-root-required'
    }
    $head = @(& git --no-pager --no-optional-locks -C $Repo -c core.fsmonitor=false -c core.untrackedCache=false -c trace2.normalTarget=0 -c trace2.eventTarget=0 -c trace2.perfTarget=0 rev-parse HEAD 2>$null)
    if ($LASTEXITCODE -ne 0 -or $head.Count -ne 1 -or ([string]$head[0]) -notmatch '^(?:[0-9a-fA-F]{40}|[0-9a-fA-F]{64})$') {
        throw 'repository-head-unavailable'
    }
    $status = @(& git --no-pager --no-optional-locks -C $Repo -c core.fsmonitor=false -c core.untrackedCache=false -c trace2.normalTarget=0 -c trace2.eventTarget=0 -c trace2.perfTarget=0 status --porcelain --untracked-files=normal 2>$null)
    if ($LASTEXITCODE -ne 0) { throw 'repository-status-unavailable' }
    # Do not expose status paths or read untracked file contents.
    return [pscustomobject]@{Head=[string]$head[0];Clean=($status.Count -eq 0)}
}

function Get-ArchiveState {
    param([string]$ArchiveRoot,[string]$Manifest,[string]$ExpectedHead,[string]$Target)
    if (-not $ArchiveRoot -and -not $Manifest) {
        return [pscustomobject]@{requested=$false;verified=$false;checked=0;reason='not-requested'}
    }
    if (-not $ArchiveRoot -or -not $Manifest) {
        return [pscustomobject]@{requested=$true;verified=$false;checked=0;reason='archive-arguments-incomplete'}
    }
    $checked=0
    try {
        $root = Get-SafeDirectory $ArchiveRoot
        if (Test-WithinPath $Target $root -IncludeSelf) { throw 'archive-in-target' }
        $manifestPath=Get-FullLocalPath $Manifest
        if (-not (Test-WithinPath $root $manifestPath) -or (Test-WithinPath $Target $manifestPath -IncludeSelf)) {
            throw 'archive-manifest-outside-scope'
        }
        $mf = Get-SafeFile $manifestPath
        if ($mf.Length -gt 1MB) { throw 'archive-manifest-too-large' }
        $record = Get-Content -LiteralPath $mf.FullName -Raw -ErrorAction Stop | ConvertFrom-Json -Depth 8 -ErrorAction Stop
        if ($null -eq $record -or $record.version -ne 1 -or
            ([string]$record.commit) -notmatch '^(?:[0-9a-fA-F]{40}|[0-9a-fA-F]{64})$' -or
            -not [string]::Equals([string]$record.commit,$ExpectedHead,[StringComparison]::OrdinalIgnoreCase)) {
            throw 'archive-commit-mismatch'
        }
        $files = @($record.files)
        if ($files.Count -lt 1 -or $files.Count -gt 64) { throw 'archive-entry-count-invalid' }
        $seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
        # First validate every path/hash before reading any listed file bytes.
        $validated=[Collections.Generic.List[object]]::new()
        foreach ($entry in $files) {
            if ($entry.path -isnot [string] -or $entry.sha256 -isnot [string]) { throw 'archive-entry-invalid' }
            $relative = [string]$entry.path
            $expected = [string]$entry.sha256
            if ([string]::IsNullOrWhiteSpace($relative) -or [IO.Path]::IsPathRooted($relative) -or
                $relative.Contains(':') -or ($relative -split '[\\/]') -contains '..' -or
                ($relative -split '[\\/]') -contains '.' -or
                $expected -notmatch '^[0-9a-fA-F]{64}$') { throw 'archive-entry-invalid' }
            $full = Get-FullLocalPath (Join-Path $root $relative)
            if (-not (Test-WithinPath $root $full) -or (Test-WithinPath $Target $full -IncludeSelf)) {
                throw 'archive-file-outside-scope'
            }
            if (-not $seen.Add($full)) { throw 'archive-duplicate-entry' }
            $item = Get-SafeFile $full
            [void]$validated.Add([pscustomobject]@{File=$item.FullName;Expected=$expected})
        }
        foreach($entry in $validated) {
            $checked++
            $actual=(Get-FileHash -LiteralPath $entry.File -Algorithm SHA256 -ErrorAction Stop).Hash
            if (-not [string]::Equals($actual,$entry.Expected,[StringComparison]::OrdinalIgnoreCase)) {
                return [pscustomobject]@{requested=$true;verified=$false;checked=$checked;reason='archive-hash-mismatch'}
            }
        }
        return [pscustomobject]@{requested=$true;verified=$true;checked=$checked;reason='verified'}
    } catch {
        # Fail closed and keep raw errors, paths and file names out of the report.
        $reason=$_.Exception.Message
        if ($reason -notin @('absolute-local-path-required','parent-segment-not-allowed','ambiguous-path-component','volume-root-not-allowed','directory-required','reparse-point-not-allowed','regular-file-required','archive-in-target','archive-manifest-outside-scope','archive-manifest-too-large','archive-commit-mismatch','archive-entry-count-invalid','archive-entry-invalid','archive-file-outside-scope','archive-duplicate-entry')) {
            $reason='archive-unreadable-or-invalid'
        }
        return [pscustomobject]@{requested=$true;verified=$false;checked=$checked;reason=$reason}
    }
}

function Get-LiveDiskSnapshot {
    param([string]$Target)
    $targetVolume = [IO.Path]::GetPathRoot($Target)
    $systemVolume = [IO.Path]::GetPathRoot([Environment]::SystemDirectory)
    if (-not $targetVolume -or -not $systemVolume) { throw 'disk-probe-failed' }
    $targetInfo = [IO.DriveInfo]::new($targetVolume)
    $systemInfo = [IO.DriveInfo]::new($systemVolume)
    return [pscustomobject]@{
        TargetFreeBytes=$targetInfo.AvailableFreeSpace
        SystemFreeBytes=$systemInfo.AvailableFreeSpace
    }
}

function Get-DiskState {
    param([string]$Target,[double]$MinTarget,[double]$MinSystem,[scriptblock]$Probe)
    try {
        $value = & $Probe $Target
        if ($null -eq $value -or $null -eq $value.TargetFreeBytes -or $null -eq $value.SystemFreeBytes) {
            throw 'disk-probe-invalid'
        }
        $targetFree=[long]$value.TargetFreeBytes
        $systemFree=[long]$value.SystemFreeBytes
        if ($targetFree -lt 0 -or $systemFree -lt 0) { throw 'disk-probe-invalid' }
        return [pscustomobject]@{
            probeOk=$true;targetFreeBytes=$targetFree;systemFreeBytes=$systemFree
            minTargetGiB=$MinTarget;minSystemGiB=$MinSystem
            targetLow=($targetFree -lt ($MinTarget * 1GB))
            systemLow=($systemFree -lt ($MinSystem * 1GB))
        }
    } catch {
        return [pscustomobject]@{probeOk=$false;targetFreeBytes=$null;systemFreeBytes=$null;minTargetGiB=$MinTarget;minSystemGiB=$MinSystem;targetLow=$true;systemLow=$true}
    }
}

function Get-LiveBuildProcesses {
    Get-CimInstance Win32_Process -Filter "Name='cargo.exe' OR Name='rustc.exe' OR Name='rustdoc.exe' OR Name='clippy-driver.exe' OR Name='link.exe' OR Name='lld-link.exe'" -ErrorAction Stop
}

function Get-ProcessState {
    param([string]$Target,[scriptblock]$Probe)
    try {
        $rows=@(& $Probe)
        $buildNames=@('cargo.exe','rustc.exe','rustdoc.exe','clippy-driver.exe','link.exe','lld-link.exe')
        $rows=@($rows|Where-Object {$_.Name -in $buildNames})
        $ids=[Collections.Generic.HashSet[long]]::new()
        $match=[Collections.Generic.HashSet[long]]::new()
        # Exact target-path component; slash style and letter case may differ.
        $pattern='(?i)(?<![a-z0-9._-])'+[regex]::Escape($Target)+'(?=\\|["''\s]|$)'
        foreach($row in $rows) {
            $id=[long]$row.ProcessId
            if ($id -le 0 -or -not $ids.Add($id)) { throw 'process-probe-invalid' }
            $cmd=([string]$row.CommandLine).Replace('/','\')
            if ($cmd -match $pattern) { [void]$match.Add($id) }
        }
        # A cargo wrapper or linker may not mention its target, but a known
        # matched parent/child build process proves the same active tree.
        do {
            $prior=$match.Count
            foreach($row in $rows){
                $id=[long]$row.ProcessId;$parent=[long]$row.ParentProcessId
                if($match.Contains($id) -and $ids.Contains($parent)){[void]$match.Add($parent)}
                if($match.Contains($parent)){[void]$match.Add($id)}
            }
        } while($match.Count -ne $prior)
        return [pscustomobject]@{probeOk=$true;targetActiveCount=$match.Count;unresolvedBuildCount=($rows.Count-$match.Count)}
    } catch {
        return [pscustomobject]@{probeOk=$false;targetActiveCount=0;unresolvedBuildCount=0}
    }
}

function Measure-SafeDirectory {
    param([string]$Path)
    $stack=[Collections.Generic.Stack[IO.DirectoryInfo]]::new()
    $stack.Push((Get-Item -LiteralPath (Get-SafeDirectory $Path) -Force))
    [long]$bytes=0;[long]$files=0;[long]$skipped=0;[long]$failures=0
    while($stack.Count -gt 0){
        $dir=$stack.Pop()
        try {
            # Recheck before descending; never follow a reparse point.
            $current=Get-Item -LiteralPath $dir.FullName -Force -ErrorAction Stop
            if(($current.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){$skipped++;continue}
            foreach($item in Get-ChildItem -LiteralPath $current.FullName -Force -ErrorAction Stop){
                if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){$skipped++;continue}
                if($item.PSIsContainer){$stack.Push($item)}else{$files++;$bytes+=$item.Length}
            }
        } catch { $failures++ }
    }
    return [pscustomobject]@{bytes=$bytes;files=$files;skippedReparse=$skipped;scanFailures=$failures}
}

function Get-InventoryState {
    param([string]$Target,[bool]$Exists)
    $observed=[Collections.Generic.List[object]]::new()
    if(-not $Exists){return [pscustomobject]@{markerValid=$false;safe=$true;note='target-not-yet-created';observedCaches=@()}}
    try{
        $marker=Get-SafeFile (Join-Path $Target 'CACHEDIR.TAG')
        if(-not (Test-WithinPath $Target $marker.FullName) -or $marker.Length -gt 4096 -or
            (Get-Content -LiteralPath $marker.FullName -TotalCount 1 -ErrorAction Stop) -ne 'Signature: 8a477f597d28d172789f06886806bc55'){
            throw 'cache-marker-invalid'
        }
    }catch{
        return [pscustomobject]@{markerValid=$false;safe=$false;note='target-not-verified-cargo-cache';observedCaches=@()}
    }
    $safe=$true
    # Exact, bounded cache paths only; never enumerate other target trees,
    # archived binaries, the repository files or system/user caches.
    $known=@('debug/incremental','release/incremental','wasm32-unknown-unknown/debug/incremental','wasm32-unknown-unknown/release/incremental','tmp')
    foreach($relative in $known){
        $candidate=Get-FullLocalPath (Join-Path $Target $relative)
        if(-not (Test-WithinPath $Target $candidate)){throw 'cache-candidate-outside-scope'}
        try{
            # Check each directory before even testing its child. Do not
            # probe through an existing external junction in a known path.
            $current=$Target
            $missing=$false
            foreach($part in $relative.Split('/')){
                $current=Join-Path $current $part
                if(-not (Test-Path -LiteralPath $current)){$missing=$true;break}
                $item=Get-Item -LiteralPath $current -Force -ErrorAction Stop
                if(($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0 -or -not $item.PSIsContainer){throw 'cache-path-unverified'}
            }
            if($missing){continue}
            $resolved=Get-SafeDirectory $current
            if(-not (Test-WithinPath $Target $resolved)){throw 'cache-candidate-outside-scope'}
            $size=Measure-SafeDirectory $resolved
            if($size.skippedReparse -gt 0 -or $size.scanFailures -gt 0){$safe=$false}
            [void]$observed.Add([pscustomobject]@{relativePath=$relative;bytes=$size.bytes;files=$size.files;skippedReparse=$size.skippedReparse;scanFailures=$size.scanFailures})
        }catch{
            $safe=$false
            [void]$observed.Add([pscustomobject]@{relativePath=$relative;bytes=$null;files=$null;skippedReparse=$null;scanFailures=1})
        }
    }
    return [pscustomobject]@{markerValid=$true;safe=$safe;note='known-cache-paths-only';observedCaches=@($observed.ToArray())}
}

function Get-NanhuBuildGuardReport {
    [CmdletBinding()]
    param(
        [Parameter(Mandatory)][string]$RepoRoot,
        [Parameter(Mandatory)][string]$ScopeRoot,
        [Parameter(Mandatory)][string]$TargetRoot,
        [string]$ArchiveRoot,
        [string]$ArchiveManifest,
        [double]$MinTargetFreeGiB=20,
        [double]$MinSystemFreeGiB=6,
        # Injectable only for isolated tests; the CLI always uses live probes.
        [scriptblock]$DiskProbe,
        [scriptblock]$ProcessProbe
    )
    if([double]::IsNaN($MinTargetFreeGiB) -or [double]::IsInfinity($MinTargetFreeGiB) -or
        [double]::IsNaN($MinSystemFreeGiB) -or [double]::IsInfinity($MinSystemFreeGiB) -or
        $MinTargetFreeGiB -le 0 -or $MinSystemFreeGiB -le 0 -or $MinTargetFreeGiB -gt 65536 -or $MinSystemFreeGiB -gt 65536){throw 'threshold-invalid'}
    $repo=Get-SafeDirectory $RepoRoot
    $scope=Get-SafeDirectory $ScopeRoot
    $proposed=Get-FullLocalPath $TargetRoot
    if(-not (Test-WithinPath $scope $proposed) -or (Test-WithinPath $proposed $repo -IncludeSelf)){throw 'target-outside-scope-or-contains-repo'}
    # Resolve the declared parent safely before checking the final child.
    $parent=Get-SafeDirectory ([IO.Path]::GetDirectoryName($proposed))
    $target=Get-FullLocalPath (Join-Path $parent ([IO.Path]::GetFileName($proposed)))
    $exists=Test-Path -LiteralPath $target
    if($exists){$target=Get-SafeDirectory $target}
    if(-not (Test-WithinPath $scope $target) -or (Test-WithinPath $target $repo -IncludeSelf)){throw 'target-outside-scope-or-contains-repo'}
    $repoState=Get-RepositoryState $repo
    $simulated=($null -ne $DiskProbe -or $null -ne $ProcessProbe)
    if($null -eq $DiskProbe){$DiskProbe={param($path) Get-LiveDiskSnapshot $path}}
    if($null -eq $ProcessProbe){$ProcessProbe={Get-LiveBuildProcesses}}
    $first=Get-ProcessState $target $ProcessProbe
    $firstDisk=Get-DiskState $target $MinTargetFreeGiB $MinSystemFreeGiB $DiskProbe
    $archive=Get-ArchiveState $ArchiveRoot $ArchiveManifest $repoState.Head $target
    $inventory=Get-InventoryState $target $exists
    # A read-only snapshot cannot grant a future removal or build operation.
    # Check pressure/activity again after scanning to catch ordinary races.
    $last=Get-ProcessState $target $ProcessProbe
    $disk=Get-DiskState $target $MinTargetFreeGiB $MinSystemFreeGiB $DiskProbe
    $activity=[pscustomobject]@{
        probeOk=($first.probeOk -and $last.probeOk)
        targetActiveCount=[math]::Max($first.targetActiveCount,$last.targetActiveCount)
        unresolvedBuildCount=[math]::Max($first.unresolvedBuildCount,$last.unresolvedBuildCount)
    }
    $disk.probeOk=($firstDisk.probeOk -and $disk.probeOk)
    $disk.targetLow=($firstDisk.targetLow -or $disk.targetLow)
    $disk.systemLow=($firstDisk.systemLow -or $disk.systemLow)
    $reasons=[Collections.Generic.List[string]]::new()
    if(-not $disk.probeOk){$reasons.Add('disk-probe-unavailable')}
    if($disk.targetLow){$reasons.Add('target-free-space-below-threshold')}
    if($disk.systemLow){$reasons.Add('system-free-space-below-threshold')}
    if(-not $activity.probeOk){$reasons.Add('process-probe-unavailable')}
    if($activity.targetActiveCount -gt 0){$reasons.Add('target-build-active')}
    if($activity.unresolvedBuildCount -gt 0){$reasons.Add('unresolved-build-process')}
    if(-not $inventory.safe){$reasons.Add('cache-inventory-unverified')}
    if($archive.requested -and -not $archive.verified){$reasons.Add('archive-verification-failed')}
    $reviewEligible=$inventory.markerValid -and $inventory.safe -and $archive.verified -and $repoState.Clean -and
        $disk.probeOk -and $activity.probeOk -and $activity.targetActiveCount -eq 0 -and $activity.unresolvedBuildCount -eq 0
    $suggestions=@()
    if($reviewEligible){$suggestions=@($inventory.observedCaches|Where-Object {$_.bytes -gt 0}|ForEach-Object {$_.relativePath})}
    return [pscustomobject]@{
        mode='read-only';probeMode=$(if($simulated){'simulation'}else{'live'})
        status=$(if($reasons.Count -eq 0){'ready-snapshot'}else{'blocked'})
        canStartBuild=($reasons.Count -eq 0)
        targetWithinScope=$true;repoVerified=$true;repoClean=$repoState.Clean
        targetRelativeToScope=[IO.Path]::GetRelativePath($scope,$target).Replace('\','/')
        disk=$disk;activity=$activity;archive=$archive;inventory=$inventory
        reasons=@($reasons.ToArray());reviewEligible=$reviewEligible
        dryRunReviewPaths=$suggestions;noDeletionPerformed=$true;noBuildAuthorization=$true
        separateExplicitScopeAndUserConfirmationRequiredForAnyCleanup=$true
    }
}

Export-ModuleMember -Function Get-NanhuBuildGuardReport
