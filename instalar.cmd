@echo off
setlocal
cd /d "%~dp0"
set "SRC="
if exist "VandoVolt.exe" set "SRC=VandoVolt.exe"
if not defined SRC if exist "target\x86_64-pc-windows-msvc\release\VandoVolt.exe" set "SRC=target\x86_64-pc-windows-msvc\release\VandoVolt.exe"
if not defined SRC if exist "target\release\VandoVolt.exe" set "SRC=target\release\VandoVolt.exe"
set "DEST=%LOCALAPPDATA%\VandoVolt"
set "LEGACY=%LOCALAPPDATA%\PeripheralBattery"
if not defined SRC (
 echo VandoVolt.exe nao encontrado. Extraia o pacote portatil ou compile primeiro usando compilar.cmd.
 pause
 exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -Command "$t = Add-Type -MemberDefinition '[DllImport(\"user32.dll\",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string c,string n); [DllImport(\"user32.dll\")] public static extern IntPtr SendMessageTimeout(IntPtr h,uint m,IntPtr w,IntPtr l,uint f,uint t,out IntPtr r);' -Name W -PassThru; $closed=$false; foreach($c in 'VandoVoltMessageWindow','PeripheralBatteryMessageWindow'){ $h=$t::FindWindow($c,$null); if($h -ne [IntPtr]::Zero){ $r=[IntPtr]::Zero; [void]$t::SendMessageTimeout($h,0x0010,[IntPtr]::Zero,[IntPtr]::Zero,3,1500,[ref]$r); $closed=$true } }; if($closed){ Start-Sleep -Milliseconds 300 }" >nul 2>&1
if not exist "%DEST%" mkdir "%DEST%"
if errorlevel 1 goto fail
if not exist "%DEST%\config.ini" if exist "%LEGACY%\config.ini" (
 copy /y "%LEGACY%\config.ini" "%DEST%\config.ini.migrating" >nul
 if errorlevel 1 goto fail
 fc /b "%LEGACY%\config.ini" "%DEST%\config.ini.migrating" >nul
 if errorlevel 1 goto fail
 move /y "%DEST%\config.ini.migrating" "%DEST%\config.ini" >nul
 if errorlevel 1 goto fail
)
copy /y "%SRC%" "%DEST%\VandoVolt.exe" >nul
if errorlevel 1 goto fail
reg add "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v VandoVolt /t REG_SZ /d "\"%DEST%\VandoVolt.exe\"" /f >nul
if errorlevel 1 goto fail
reg delete "HKCU\Software\Microsoft\Windows\CurrentVersion\Run" /v PeripheralBattery /f >nul 2>&1
start "" "%DEST%\VandoVolt.exe"
echo VandoVolt instalado para seu usuario e configurado para iniciar com o Windows.
pause
exit /b 0
:fail
if exist "%DEST%\config.ini.migrating" del "%DEST%\config.ini.migrating"
echo Falha na instalacao. Feche o VandoVolt caso esteja aberto e tente novamente. As configuracoes antigas foram preservadas.
pause
exit /b 1
