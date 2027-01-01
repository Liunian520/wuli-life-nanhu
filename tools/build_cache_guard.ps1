#requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$RepoRoot,
    [Parameter(Mandatory)][string]$ScopeRoot,
    [Parameter(Mandatory)][string]$TargetRoot,
    [string]$ArchiveRoot,
    [string]$ArchiveManifest,
    [double]$MinTargetFreeGiB=20,
    [double]$MinSystemFreeGiB=6
)
$ErrorActionPreference='Stop'
try {
    if(-not $IsWindows){throw 'windows-only'}
    Import-Module (Join-Path $PSScriptRoot 'build_cache_guard.psm1') -Force
    $report=Get-NanhuBuildGuardReport @PSBoundParameters
    $report|ConvertTo-Json -Depth 10
    if(-not $report.canStartBuild){exit 2}
    exit 0
}catch{
    $reason=$_.Exception.Message
    # Never print a raw exception, command line, host name or local path.
    if($reason -notin @('windows-only','absolute-local-path-required','parent-segment-not-allowed','ambiguous-path-component','volume-root-not-allowed','directory-required','regular-file-required','reparse-point-not-allowed','repository-boundary-invalid','git-repository-required','repository-root-required','repository-head-unavailable','repository-status-unavailable','git-environment-override','target-outside-scope-or-contains-repo','cache-candidate-outside-scope','threshold-invalid')){
        $reason='diagnostic-failed-closed'
    }
    [pscustomobject]@{mode='read-only';status='blocked';canStartBuild=$false;reason=$reason;noDeletionPerformed=$true;noBuildAuthorization=$true;separateExplicitScopeAndUserConfirmationRequiredForAnyCleanup=$true}|ConvertTo-Json -Depth 3
    exit 2
}
