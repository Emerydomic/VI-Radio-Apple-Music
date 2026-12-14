$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot/.."
try {
 & "$env:WINDIR/Microsoft.NET/Framework64/v4.0.30319/csc.exe" /nologo /target:winexe /optimize+ /out:dist\AppleControls.exe /resource:assets\apple-wheel.png,wheel.png tools\AppleControls.cs
 if($LASTEXITCODE){throw 'Error al compilar el panel'}
}finally{Pop-Location}

