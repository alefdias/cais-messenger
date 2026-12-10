param(
    [Parameter(Mandatory = $true)]
    [string]$Pfx,

    [Parameter(Mandatory = $true)]
    [string]$Senha,

    [Parameter(Mandatory = $true)]
    [string]$Arquivo
)

$ErrorActionPreference = 'Stop'

if (-not (Test-Path -LiteralPath $Pfx)) {
    Write-Error "Arquivo de certificado (.pfx) não encontrado: $Pfx"
    exit 1
}

if (-not (Test-Path -LiteralPath $Arquivo)) {
    Write-Error "Arquivo alvo não encontrado: $Arquivo"
    exit 1
}

$signtool = (Get-Command signtool -ErrorAction SilentlyContinue)?.Source
if (-not $signtool) {
    $kitsRoot = "${env:ProgramFiles(x86)}\Windows Kits\10\bin"
    if (Test-Path $kitsRoot) {
        $signtool = Get-ChildItem -Path $kitsRoot -Filter 'signtool.exe' -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match '\\x64\\' } |
            Sort-Object FullName -Descending |
            Select-Object -First 1 -ExpandProperty FullName
    }
}

if (-not $signtool) {
    Write-Error "signtool.exe não encontrado. Instale o Windows 10/11 SDK ou adicione signtool ao PATH."
    exit 1
}

& $signtool sign /f $Pfx /p $Senha /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 $Arquivo
if ($LASTEXITCODE -ne 0) {
    Write-Error "Falha ao assinar o arquivo: $Arquivo (código $LASTEXITCODE)"
    exit $LASTEXITCODE
}

Write-Host "Assinatura concluída com sucesso: $Arquivo"

