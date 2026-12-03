param([switch]$Offline)
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
try {
 if(!(Test-Path -LiteralPath 'node_modules\.bin\vite.cmd')) {
  if($Offline){npm.cmd ci --offline --no-audit --no-fund}else{npm.cmd ci --no-audit --no-fund}
  if($LASTEXITCODE -ne 0){exit $LASTEXITCODE}
 }
 npm.cmd run build
 if($LASTEXITCODE -ne 0){exit $LASTEXITCODE}
 $argsList=@('build','--release','--locked','--features','custom-protocol','--manifest-path','src-tauri\Cargo.toml')
 if($Offline){$argsList+='--offline'}
 & cargo @argsList
 if($LASTEXITCODE -ne 0){exit $LASTEXITCODE}
} finally {Pop-Location}