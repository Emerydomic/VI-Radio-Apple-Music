# Run after cargo build --locked --release in asi/.
$ErrorActionPreference = 'Stop'
Push-Location "$PSScriptRoot/.."
try {
    $version = (Get-Content asi/Cargo.toml | Select-String '^version = "([^"]+)"$' | Select-Object -First 1).Matches[0].Groups[1].Value
    if ($version -notmatch '^\d+\.\d+\.\d+(-rc\.\d+)?$') { throw 'Invalid version' }
    $name = "apple-v$version"
    $out = New-Item -ItemType Directory -Force -Path out
    $zip = Join-Path $out.FullName "$name.zip"
    & ./tools/build-controls.ps1
    Copy-Item asi/target/release/vi_radio.dll dist/apple_radio.asi
    $files = 'apple_radio.asi','AppleControls.exe','apple_icon_rgba.bin','apple_radio.toml'
    if ((Get-Item dist/apple_icon_rgba.bin).Length -ne 262144) { throw 'Invalid RGBA icon' }
    $paths = foreach ($file in $files) { "dist/$file" }
    Compress-Archive -LiteralPath $paths -DestinationPath $zip -Force
    $archive = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        if ($archive.Entries.Count -ne $files.Count) { throw 'Unexpected entry count' }
        $lines = foreach ($file in $files) {
            $entry = $archive.GetEntry($file)
            if (!$entry -or !$entry.Length) { throw "Missing or empty file $file" }
            $stream = $entry.Open()
            try { $hash = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash }
            finally { $stream.Dispose() }
            if ($hash -ne (Get-FileHash "dist/$file" -Algorithm SHA256).Hash) { throw "Checksum mismatch $file" }
            "$hash  $file"
        }
    } finally { $archive.Dispose() }
    $lines += "$((Get-FileHash $zip -Algorithm SHA256).Hash)  $name.zip"
    $lines | Set-Content "$($out.FullName)/$name.sha256.txt" -Encoding ascii
    $lines
} finally { Pop-Location }