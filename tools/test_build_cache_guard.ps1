#requires -Version 7.0
# Windows-only, isolated test fixtures. The production tool never deletes.
Set-StrictMode -Version Latest
$ErrorActionPreference='Stop'
Import-Module (Join-Path $PSScriptRoot 'build_cache_guard.psm1') -Force
function Assert-True([bool]$Value,[string]$Label){if(-not $Value){throw "failed: $Label"}}
function Assert-Throws([scriptblock]$Action,[string]$Label){$caught=$false;try{& $Action|Out-Null}catch{$caught=$true};Assert-True $caught $Label}
function Assert-Contains($Values,[string]$Value){Assert-True ($Value -in @($Values)) "missing $Value"}
function Write-Bytes([string]$Path,[int]$Count){[IO.File]::WriteAllBytes($Path,([byte[]]::new($Count)))}
$parent=[IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd([char[]]@('\','/'))
$fixtureName='nanhu-guard-fixture-'+[guid]::NewGuid().ToString('N')
$fixture=[IO.Path]::GetFullPath((Join-Path $parent $fixtureName))
if(-not $fixture.StartsWith($parent+'\',[StringComparison]::OrdinalIgnoreCase)){throw 'fixture outside temp'}
New-Item -ItemType Directory -Path $fixture|Out-Null
$junction=$null
try{
    $repo=Join-Path $fixture 'repo';$scope=Join-Path $fixture 'cache';$target=Join-Path $scope 'target'
    $archive=Join-Path $fixture 'archive';$outside=Join-Path $fixture 'cache-other'
    foreach($d in @($repo,$scope,$target,$archive,$outside,(Join-Path $target 'release'),(Join-Path $target 'release/incremental'),(Join-Path $target 'wasm32-unknown-unknown'),(Join-Path $target 'wasm32-unknown-unknown/release'),(Join-Path $target 'wasm32-unknown-unknown/release/incremental'),(Join-Path $target 'tmp'),(Join-Path $archive 'bin'))){New-Item -ItemType Directory -Path $d -Force|Out-Null}
    '[package]'|Set-Content -Encoding utf8 (Join-Path $repo 'Cargo.toml')
    & git -C $repo init -q --template=
    if($LASTEXITCODE -ne 0){throw 'fixture git init'}
    & git -C $repo -c core.attributesfile=NUL add Cargo.toml
    if($LASTEXITCODE -ne 0){throw 'fixture git add'}
    $hooks=Join-Path $fixture 'empty-hooks';New-Item -ItemType Directory -Path $hooks|Out-Null
    & git -C $repo -c "core.hooksPath=$hooks" -c user.name=Fixture -c user.email=fixture@example.invalid -c commit.gpgsign=false commit -qm fixture
    if($LASTEXITCODE -ne 0){throw 'fixture git commit'}
    $head=(& git -C $repo rev-parse HEAD).Trim()
    $marker=Join-Path $target 'CACHEDIR.TAG'
    'Signature: 8a477f597d28d172789f06886806bc55'|Set-Content -Encoding utf8 $marker
    $releaseCache=Join-Path $target 'release/incremental/cache.bin'
    $wasmCache=Join-Path $target 'wasm32-unknown-unknown/release/incremental/cache.bin'
    $tmpCache=Join-Path $target 'tmp/cache.bin'
    $protected=Join-Path $target 'release/nanhu.exe'
    $other=Join-Path $outside 'outside.bin'
    $archiveExe=Join-Path $archive 'bin/app.exe'
    $archiveWasm=Join-Path $archive 'bin/app.wasm'
    Write-Bytes $releaseCache 64;Write-Bytes $wasmCache 32;Write-Bytes $tmpCache 7
    Write-Bytes $protected 5;Write-Bytes $other 4096;Write-Bytes $archiveExe 11;Write-Bytes $archiveWasm 19
    $manifest=Join-Path $archive 'manifest.json'
    function Set-Manifest([string]$Commit=$head,[string]$FirstPath='bin/app.exe',[string]$FirstHash=(Get-FileHash -LiteralPath $archiveExe).Hash){
        [pscustomobject]@{version=1;commit=$Commit;files=@(
            [pscustomobject]@{path=$FirstPath;sha256=$FirstHash},
            [pscustomobject]@{path='bin/app.wasm';sha256=(Get-FileHash -LiteralPath $archiveWasm).Hash}
        )}|ConvertTo-Json -Depth 5|Set-Content -Encoding utf8 $manifest
    }
    Set-Manifest
    $normal=@{RepoRoot=$repo;ScopeRoot=$scope;TargetRoot=$target;ArchiveRoot=$archive;ArchiveManifest=$manifest;DiskProbe={param($t)[pscustomobject]@{TargetFreeBytes=40GB;SystemFreeBytes=12GB}};ProcessProbe={@()}}
    function Invoke-Guard([hashtable]$Overrides=@{}) {
        $argsMap=@{};foreach($key in $normal.Keys){$argsMap[$key]=$normal[$key]}
        foreach($key in $Overrides.Keys){$argsMap[$key]=$Overrides[$key]}
        Get-NanhuBuildGuardReport @argsMap
    }

    function Snapshot-Fixture {
        Get-ChildItem -LiteralPath $fixture -Force -Recurse -File | ForEach-Object {
            [pscustomobject]@{relative=[IO.Path]::GetRelativePath($fixture,$_.FullName);hash=(Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash;writeTime=$_.LastWriteTimeUtc.Ticks}
        } | Sort-Object relative | ConvertTo-Json -Depth 4 -Compress
    }
    # At this point there are no reparse fixtures. Prove a complete ordinary
    # report changes no fixture byte, artifact, Git index or file write timestamp.
    $beforeReport=Snapshot-Fixture
    $baseline=Invoke-Guard
    Assert-True ((Snapshot-Fixture) -eq $beforeReport) 'diagnostic changed no file in isolated fixture'
    Assert-True $baseline.canStartBuild 'valid scoped target and sufficient disk'
    Assert-True ($baseline.probeMode -eq 'simulation') 'injected probes identified'
    Assert-True ($baseline.targetRelativeToScope -eq 'target') 'relative target only'
    Assert-True $baseline.noDeletionPerformed 'read-only mode'
    Assert-True $baseline.separateExplicitScopeAndUserConfirmationRequiredForAnyCleanup 'no cleanup authorization'
    # Live APIs against the isolated fixture only, never the owner's target.
    # A separate compiler elsewhere may legitimately make this snapshot blocked.
    $cliLive=Join-Path $PSScriptRoot 'build_cache_guard.ps1'
    $liveBefore=Snapshot-Fixture
    $liveRaw=@(& pwsh -NoProfile -File $cliLive -RepoRoot $repo -ScopeRoot $scope -TargetRoot $target -MinTargetFreeGiB 1 -MinSystemFreeGiB 1)
    $liveCode=$LASTEXITCODE
    $live=($liveRaw -join [Environment]::NewLine)|ConvertFrom-Json
    Assert-True ($liveCode -in @(0,2) -and $live.probeMode -eq 'live' -and $live.disk.probeOk -and $live.activity.probeOk) 'live Windows probe smoke on isolated fixture'
    Assert-True (-not (($liveRaw -join [Environment]::NewLine).Contains($fixtureName))) 'live CLI redacts fixture absolute paths'
    Assert-True ((Snapshot-Fixture) -eq $liveBefore) 'live CLI wrote no fixture file or Git index'
    Write-Output 'PASS live Windows disk/process probe on isolated fixture, no writes'

    # 1. Scope and exact containment, including a sibling-prefix trap.
    Assert-Throws {Invoke-Guard @{TargetRoot=$outside}} 'sibling prefix outside scope'
    Assert-Throws {Invoke-Guard @{TargetRoot=$scope}} 'scope itself denied'
    Assert-Throws {Invoke-Guard @{ScopeRoot=$fixture;TargetRoot=$repo}} 'repo itself denied'
    Assert-Throws {Invoke-Guard @{TargetRoot=(Join-Path $scope '..\cache\target')}} 'parent segment denied'
    $prospective=Invoke-Guard @{TargetRoot=(Join-Path $scope 'fresh')}
    Assert-True ($prospective.canStartBuild -and -not $prospective.reviewEligible -and -not (Test-Path -LiteralPath (Join-Path $scope 'fresh'))) 'new target not created'
    $cli=Join-Path $PSScriptRoot 'build_cache_guard.ps1'
    $badCliRaw=@(& pwsh -NoProfile -File $cli -RepoRoot $repo -ScopeRoot $scope -TargetRoot $outside)
    $badCliCode=$LASTEXITCODE
    $badCli=($badCliRaw -join [Environment]::NewLine)|ConvertFrom-Json
    Assert-True ($badCliCode -eq 2 -and -not $badCli.canStartBuild -and $badCli.noDeletionPerformed) 'CLI invalid scope fails closed'
    Assert-True (-not (($badCliRaw -join [Environment]::NewLine).Contains($fixtureName))) 'CLI failure hides private path'
    Assert-Throws {Invoke-Guard @{TargetRoot=$target.ToUpperInvariant()}} 'case-mismatched boundary denied'
    Assert-Throws {Invoke-Guard @{TargetRoot=(Join-Path $scope 'target.')}} 'ambiguous trailing dot denied'
    Assert-Throws {Invoke-Guard @{TargetRoot=(Join-Path $scope 'target ')}} 'ambiguous trailing space denied'
    Assert-Throws {Invoke-Guard @{TargetRoot=(Join-Path $scope 'CON')}} 'reserved device name denied'
    Assert-Throws {Invoke-Guard @{TargetRoot=(Join-Path $scope 'target*')}} 'wildcard path denied'
    $symbolScope=Join-Path $fixture 'cache [fixture] & space'
    $symbolTarget=Join-Path $symbolScope 'target name'
    [IO.Directory]::CreateDirectory($symbolScope)|Out-Null;[IO.Directory]::CreateDirectory($symbolTarget)|Out-Null
    'Signature: 8a477f597d28d172789f06886806bc55'|Set-Content -Encoding utf8 -LiteralPath (Join-Path $symbolTarget 'CACHEDIR.TAG')
    $symbols=Invoke-Guard @{ScopeRoot=$symbolScope;TargetRoot=$symbolTarget;ArchiveRoot='';ArchiveManifest=''}
    Assert-True ($symbols.canStartBuild -and $symbols.targetRelativeToScope -eq 'target name') 'literal valid special symbols'
    $priorGitDir=[Environment]::GetEnvironmentVariable('GIT_DIR')
    try{
        [Environment]::SetEnvironmentVariable('GIT_DIR',(Join-Path $outside 'wrong-git'))
        Assert-Throws {Invoke-Guard} 'Git environment redirect denied'
        $badGitRaw=@(& pwsh -NoProfile -File $cli -RepoRoot $repo -ScopeRoot $scope -TargetRoot $target)
        $badGitCode=$LASTEXITCODE
        $badGit=($badGitRaw -join [Environment]::NewLine)|ConvertFrom-Json
        Assert-True ($badGitCode -eq 2 -and $badGit.reason -eq 'git-environment-override') 'CLI Git env redirect fail closed'
        Assert-True (-not (($badGitRaw -join [Environment]::NewLine).Contains($fixtureName))) 'CLI Git error redacted'
    }finally{if([string]::IsNullOrEmpty($priorGitDir)){Remove-Item -LiteralPath Env:GIT_DIR -ErrorAction SilentlyContinue}else{[Environment]::SetEnvironmentVariable('GIT_DIR',$priorGitDir)}}
    $priorTrace=[Environment]::GetEnvironmentVariable('GIT_TRACE')
    $traceFile=Join-Path $fixture 'unexpected-trace.txt'
    try{
        [Environment]::SetEnvironmentVariable('GIT_TRACE',$traceFile)
        Assert-Throws {Invoke-Guard} 'Git trace-to-file environment denied'
        Assert-True (-not (Test-Path -LiteralPath $traceFile)) 'no Git trace file created'
    }finally{if([string]::IsNullOrEmpty($priorTrace)){Remove-Item -LiteralPath Env:GIT_TRACE -ErrorAction SilentlyContinue}else{[Environment]::SetEnvironmentVariable('GIT_TRACE',$priorTrace)}}
    Write-Output 'PASS scope containment, special paths, Git environment and read-only prospective path'



    # 2. Separate low space conditions and a failed disk probe.
    $lowTarget=Invoke-Guard @{DiskProbe={param($t)[pscustomobject]@{TargetFreeBytes=19GB;SystemFreeBytes=12GB}}}
    Assert-True (-not $lowTarget.canStartBuild) 'target low space'
    Assert-Contains $lowTarget.reasons 'target-free-space-below-threshold'
    $lowSystem=Invoke-Guard @{DiskProbe={param($t)[pscustomobject]@{TargetFreeBytes=40GB;SystemFreeBytes=5GB}}}
    Assert-True (-not $lowSystem.canStartBuild) 'system low space'
    Assert-Contains $lowSystem.reasons 'system-free-space-below-threshold'
    $noDisk=Invoke-Guard @{DiskProbe={throw 'simulated disk failure'}}
    Assert-True (-not $noDisk.canStartBuild -and -not $noDisk.reviewEligible) 'disk probe unavailable fails closed'
    $diskCounter=[ref]0
    $racingDisk={param($t)$diskCounter.Value++;[pscustomobject]@{TargetFreeBytes=$(if($diskCounter.Value -eq 1){40GB}else{19GB});SystemFreeBytes=12GB}}.GetNewClosure()
    $changedDisk=Invoke-Guard @{DiskProbe=$racingDisk}
    Assert-True (-not $changedDisk.canStartBuild) 'second disk sample caught low space'
    $badDisk=Invoke-Guard @{DiskProbe={param($t)[pscustomobject]@{TargetFreeBytes=-1;SystemFreeBytes=12GB}}}
    Assert-True (-not $badDisk.canStartBuild -and -not $badDisk.reviewEligible) 'malformed disk values'
    Write-Output 'PASS target/system drive thresholds and probe race'

    # 3. Process identification and ambiguity. No real process is started/stopped.
    $slashTarget=$target.Replace('\','/')
    $rows=@(
        [pscustomobject]@{Name='cargo.exe';ProcessId=10;ParentProcessId=1;CommandLine='cargo build'},
        [pscustomobject]@{Name='rustc.exe';ProcessId=11;ParentProcessId=10;CommandLine=('rustc --out-dir "'+$slashTarget+'/release/deps"')},
        [pscustomobject]@{Name='link.exe';ProcessId=12;ParentProcessId=11;CommandLine='link output'},
        [pscustomobject]@{Name='cargo.exe';ProcessId=13;ParentProcessId=1;CommandLine='cargo test elsewhere'}
    )
    $activity=Invoke-Guard @{ProcessProbe={ $rows }.GetNewClosure()}
    Assert-True ($activity.activity.targetActiveCount -eq 3 -and $activity.activity.unresolvedBuildCount -eq 1) 'target process tree and ambiguous compiler'
    Assert-True (-not $activity.canStartBuild -and -not $activity.reviewEligible) 'active/unknown denied'
    $prefixRows=@([pscustomobject]@{Name='rustc.exe';ProcessId=20;ParentProcessId=1;CommandLine=('rustc --out-dir "'+$target+'-other\release"')})
    $prefix=Invoke-Guard @{ProcessProbe={$prefixRows}.GetNewClosure()}
    Assert-True ($prefix.activity.targetActiveCount -eq 0 -and $prefix.activity.unresolvedBuildCount -eq 1 -and -not $prefix.reviewEligible) 'process path prefix not falsely matched'
    $unknown=Invoke-Guard @{ProcessProbe={throw 'simulated CIM failure'}}
    Assert-True (-not $unknown.canStartBuild -and -not $unknown.reviewEligible) 'process probe unavailable'
    $procCounter=[ref]0
    $racingProc={$procCounter.Value++;if($procCounter.Value -gt 1){$rows}}.GetNewClosure()
    $raced=Invoke-Guard @{ProcessProbe=$racingProc}
    Assert-True (-not $raced.canStartBuild -and $raced.activity.targetActiveCount -eq 3) 'second process sample caught active compiler'
    $nullRows=@([pscustomobject]@{Name='cargo.exe';ProcessId=33;ParentProcessId=1;CommandLine=$null})
    $nullCommand=Invoke-Guard @{ProcessProbe={$nullRows}.GetNewClosure()}
    Assert-True ($nullCommand.activity.unresolvedBuildCount -eq 1 -and -not $nullCommand.canStartBuild -and -not $nullCommand.reviewEligible) 'missing command line remains unresolved'
    Write-Output 'PASS process tree matching, ambiguity, prefix and race'


    # 4. Archive integrity and scope. Files here are only synthetic test bytes.
    Assert-True ($baseline.archive.verified -and $baseline.archive.checked -eq 2) 'archive verified'
    Write-Bytes $archiveExe 12
    $bad=Invoke-Guard
    Assert-True (-not $bad.archive.verified -and -not $bad.reviewEligible) 'changed archive rejected'
    Assert-True ($bad.archive.reason -eq 'archive-hash-mismatch') 'hash mismatch reason'
    Write-Bytes $archiveExe 11
    Set-Manifest -Commit ('0'*40)
    $wrong=Invoke-Guard
    Assert-True (-not $wrong.archive.verified -and -not $wrong.reviewEligible) 'wrong commit'
    Set-Manifest -FirstPath 'bin/app.exe:stream'
    $ads=Invoke-Guard
    Assert-True (-not $ads.archive.verified -and $ads.archive.checked -eq 0) 'alternate data stream path denied'
    Set-Manifest -FirstPath '../cache-other/outside.bin'

    $escape=Invoke-Guard
    Assert-True (-not $escape.archive.verified -and $escape.archive.checked -eq 0) 'archive escape denied before hash'
    Set-Manifest -FirstPath 'bin/app.wasm' -FirstHash (Get-FileHash -LiteralPath $archiveWasm).Hash
    $duplicate=Invoke-Guard
    Assert-True (-not $duplicate.archive.verified -and $duplicate.archive.checked -eq 0) 'duplicate path denied'
    Set-Manifest
    $absent=Invoke-Guard @{ArchiveRoot='';ArchiveManifest=''}
    Assert-True ($absent.canStartBuild -and -not $absent.reviewEligible) 'preflight without archive not cleanup review'
    $toml=Join-Path $repo 'Cargo.toml'
    $tomlBefore=[IO.File]::ReadAllBytes($toml)
    Add-Content -LiteralPath $toml '# fixture dirty'
    $dirty=Invoke-Guard
    Assert-True (-not $dirty.repoClean -and -not $dirty.reviewEligible) 'dirty worktree never approved for cache review'
    [IO.File]::WriteAllBytes($toml,$tomlBefore)
    $archiveLink=Join-Path $archive 'fixture-link'
    New-Item -ItemType Junction -Path $archiveLink -Target $outside |Out-Null
    try{
        Set-Manifest -FirstPath 'fixture-link/outside.bin' -FirstHash (Get-FileHash -LiteralPath $other).Hash
        $linkedArchive=Invoke-Guard
        Assert-True (-not $linkedArchive.archive.verified -and $linkedArchive.archive.checked -eq 0) 'archive junction rejected before hashing'
    }finally{
        $archiveLinkItem=Get-Item -LiteralPath $archiveLink -Force
        if($archiveLinkItem.FullName.StartsWith($fixture+'\',[StringComparison]::OrdinalIgnoreCase) -and ($archiveLinkItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){[IO.Directory]::Delete($archiveLinkItem.FullName,$false)}else{throw 'fixture archive-link boundary'}
        Set-Manifest
    }
    Write-Output 'PASS archive current HEAD/hash, scope and duplicate validation'

    # 5. Only known generated cache paths, exact byte counts, no cleanup.
    Assert-True ($baseline.reviewEligible -and $baseline.dryRunReviewPaths.Count -eq 3) 'read-only review candidates'
    Assert-True (($baseline.inventory.observedCaches|Measure-Object bytes -Sum).Sum -eq 103) 'known cache bytes'
    Assert-True (($baseline.inventory.observedCaches|Measure-Object files -Sum).Sum -eq 3) 'known cache file count'
    Assert-True (-not ($baseline.dryRunReviewPaths -contains 'release/nanhu.exe')) 'release binary not a cache candidate'
    $before=(Get-FileHash -LiteralPath $protected).Hash
    'invalid-cache-marker'|Set-Content -Encoding utf8 $marker
    $invalidMarker=Invoke-Guard
    Assert-True (-not $invalidMarker.canStartBuild -and -not $invalidMarker.reviewEligible) 'unverified target blocked'
    'Signature: 8a477f597d28d172789f06886806bc55'|Set-Content -Encoding utf8 $marker
    $junction=Join-Path $target 'release/incremental/test-junction'
    New-Item -ItemType Junction -Path $junction -Target $outside|Out-Null
    $linked=Invoke-Guard
    Assert-True (-not $linked.inventory.safe -and -not $linked.reviewEligible -and -not $linked.canStartBuild) 'external junction in generated subtree denied'
    Assert-True (($linked.inventory.observedCaches|Where-Object relativePath -eq 'release/incremental').bytes -eq 64) 'junction target not scanned'
    Assert-True ((Get-FileHash -LiteralPath $protected).Hash -eq $before) 'protected executable unchanged'
    $symbolic=Join-Path $target 'tmp/fixture-symbolic-link'
    $symlinkCreated=$false
    try{
        New-Item -ItemType SymbolicLink -Path $symbolic -Target $other -ErrorAction Stop|Out-Null
        $symlinkCreated=$true
    }catch{Write-Output 'SKIP symbolic link unavailable; mandatory real junction already verified'}
    if($symlinkCreated){
        try{
            $linkedFile=Invoke-Guard
            Assert-True (-not $linkedFile.inventory.safe -and (($linkedFile.inventory.observedCaches|Where-Object relativePath -eq 'tmp').bytes -eq 7)) 'file symlink skipped'
            Write-Output 'PASS real file symlink skipped'
        }finally{
            $symItem=Get-Item -LiteralPath $symbolic -Force
            if($symItem.FullName.StartsWith($fixture+'\',[StringComparison]::OrdinalIgnoreCase) -and ($symItem.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){[IO.File]::Delete($symItem.FullName)}else{throw 'fixture symlink boundary'}
        }
    }
    Assert-True ((Get-Item -LiteralPath $other).Length -eq 4096) 'outside sentinel unchanged'

    Assert-True ((Get-Item -LiteralPath $releaseCache).Length -eq 64 -and (Get-Item -LiteralPath $wasmCache).Length -eq 32 -and (Get-Item -LiteralPath $tmpCache).Length -eq 7) 'cache fixture files unchanged'
    $json=$baseline|ConvertTo-Json -Depth 10
    Assert-True (-not $json.Contains($fixtureName) -and -not $json.Contains('commandLine')) 'report excludes absolute fixture paths and command line'
    Write-Output 'PASS read-only bounded cache inventory, marker and junction safety, artifact preservation'
}finally{
    # Test-only cleanup of this exact generated fixture, never arbitrary user paths.
    if($junction -and (Test-Path -LiteralPath $junction)){
        $link=Get-Item -LiteralPath $junction -Force
        if($link.FullName.StartsWith($fixture+'\',[StringComparison]::OrdinalIgnoreCase) -and ($link.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){
            [IO.Directory]::Delete($link.FullName,$false)
        }else{throw 'fixture link cleanup boundary'}
    }
    $item=Get-Item -LiteralPath $fixture -Force
    if($item.FullName -ne $fixture -or -not $item.FullName.StartsWith($parent+'\',[StringComparison]::OrdinalIgnoreCase) -or
        $item.Name -ne $fixtureName -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw 'fixture cleanup boundary'}
    Remove-Item -LiteralPath $item.FullName -Recurse -Force
}
