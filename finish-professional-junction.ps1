# Jalankan SETELAH reboot: folder kosong project-4 terhapus otomatis saat boot,
# lalu script ini membuat junction yang tertunda.
$src = "C:\Users\tama\Documents\professional-projects-expert"
$dst = "E:\Projects\professional-projects-expert"
if (Test-Path $src) {
    $item = Get-Item $src -Force
    if ($item.LinkType -eq "Junction") { Write-Output "sudah jadi junction, tidak ada yang dilakukan."; exit 0 }
    $remaining = (Get-ChildItem $src -Recurse -Force -ErrorAction SilentlyContinue | Measure-Object).Count
    if ($remaining -gt 0) { Write-Output "masih ada $remaining item di $src — batal."; exit 1 }
    Remove-Item $src -Recurse -Force
}
New-Item -ItemType Junction -Path $src -Target $dst | Out-Null
Write-Output "junction dibuat: $src -> $dst"
