@echo off
setlocal
echo O VandoVolt sera encerrado e removido da inicializacao do Windows.
pause
powershell -NoProfile -ExecutionPolicy Bypass -Command "$t = Add-Type -MemberDefinition '[DllImport(\"user32.dll\",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c,string n); [DllImport(\"user32.dll\")] public static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr w,IntPtr l,uint f,uint t,out IntPtr r);' -Name W -PassThru; $closed=$false; foreach($c in 'VandoVoltMessageWindow','PeripheralBatteryMessageWindow'){ $h=$t::FindWindow($c,$null); if($h -ne [IntPtr]::Zero){ $r=[IntPtr]::Zero; [void]$t::SendMessageTimeout($h,0x0010,[IntPtr]::Zero,[IntPtr]::Zero,3,1500,[ref]$r); $closed=$true } }; if($closed){ Start-Sleep -Milliseconds 300 }" >nul 2>&1
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v VandoVolt /f >nul 2>&1
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v PeripheralBattery /f >nul 2>&1
if exist "%LOCALAPPDATA%\VandoVolt\VandoVolt.exe" del "%LOCALAPPDATA%\VandoVolt\VandoVolt.exe"
if exist "%LOCALAPPDATA%\VandoVolt\VandoVolt.exe" (
 echo Nao foi possivel remover VandoVolt.exe. Feche o aplicativo pelo menu Sair e tente novamente.
 pause
 exit /b 1
)
echo VandoVolt removido. As configuracoes locais em %%LOCALAPPDATA%%\VandoVolt foram preservadas.
pause
exit /b 0
