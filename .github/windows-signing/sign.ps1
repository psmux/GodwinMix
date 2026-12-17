# Signs the files named on the command line with the certificate login.ps1
# found, and timestamps each signature at Certum's RFC 3161 server so it stays
# valid after the certificate expires. The flags are the ones in Certum's own
# signtool guide:
# https://www.files.certum.eu/documents/manual_en/Signing_with_the_use_of_jarsigner_tool_and_signtool.pdf
#
# Used twice in the release: on its own for the files staged before
# `cargo tauri build`, and as Tauri's bundle.windows.signCommand, which calls
# it once per file with the path in place of %1.
#
# signtool takes many files in one call, and each call opens one smart card
# session, so files go in batches. A batch that fails is tried again twice,
# because the timestamp server refusing a request now and then is the usual
# reason, and signing a file again replaces its signature rather than adding
# a second one.
param([Parameter(Mandatory, ValueFromRemainingArguments)] [object[]] $Files)
# Lists passed as one argument are flattened, so both `a b` and `@(a, b)` work.
$Files = @($Files | ForEach-Object { $_ } | ForEach-Object { [string]$_ })
$ErrorActionPreference = 'Stop'

if (-not $env:SIGNTOOL -or -not $env:SIGN_THUMBPRINT) {
    throw 'SIGNTOOL and SIGN_THUMBPRINT are not set; run login.ps1 first'
}
$common = @('sign', '/sha1', $env:SIGN_THUMBPRINT, '/fd', 'sha256',
            '/tr', 'http://time.certum.pl', '/td', 'sha256', '/d', 'GodwinMix')
# One CERTUM-LEDGER line per file, for certumtracker
# (computersrmyfriends/certumtracker), which counts this certificate's
# signatures against Certum's 5000 a month. In GitHub Actions the line is in
# the job log; on a PC signing by hand it is also appended to
# $env:CERTUM_LEDGER, by default C:\ProgramData\certum-ledger\ledger.jsonl.
# A failed batch is written with ok false, since signtool may have signed
# some of its files before it stopped. Nothing here can stop the signing.
function Write-Ledger([string[]] $Signed, [bool] $Ok, [int] $Try) {
    try {
        $path = if ($env:CERTUM_LEDGER) { $env:CERTUM_LEDGER } else {
            Join-Path $env:ProgramData 'certum-ledger\ledger.jsonl' }
        foreach ($f in $Signed) {
            $sha = if ($Ok) { (Get-FileHash -LiteralPath $f -Algorithm SHA256).Hash.ToLower() } else { $null }
            $line = [ordered]@{
                v = 1; time = [DateTime]::UtcNow.ToString('o'); host = $env:COMPUTERNAME
                repo = $env:GITHUB_REPOSITORY; run = $env:GITHUB_RUN_ID
                file = [IO.Path]::GetFileName($f); sha256 = $sha; ok = $Ok; try = $Try
            } | ConvertTo-Json -Compress
            Write-Host "CERTUM-LEDGER $line"
            if (-not $env:GITHUB_ACTIONS) {
                New-Item -ItemType Directory -Force -Path (Split-Path $path) | Out-Null
                Add-Content -LiteralPath $path -Value $line -Encoding utf8
            }
        }
    } catch {
        Write-Host "certum ledger not written: $($_.Exception.Message)"
    }
}

$batch = 25
for ($start = 0; $start -lt $Files.Count; $start += $batch) {
    $chunk = @($Files[$start..([Math]::Min($start + $batch, $Files.Count) - 1)])
    for ($try = 1; ; $try++) {
        & $env:SIGNTOOL @common @chunk
        $code = $LASTEXITCODE
        Write-Ledger $chunk ($code -eq 0) $try
        if ($code -eq 0) { break }
        if ($try -ge 3) { throw "signtool exited $code signing $($chunk -join ', ')" }
        Write-Host "signtool exited $code, trying again in $(10 * $try) s"
        Start-Sleep (10 * $try)
    }
}
