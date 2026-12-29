VandoVolt — Portable Distribution (Windows 11 x64)
Official repository & releases: https://github.com/vandonsc/vandovolt/releases
License: MIT (see LICENSE and THIRD_PARTY_NOTICES.md)

========================================================================
ENGLISH
========================================================================

1. HOW TO RUN (NO RUST OR BUILD TOOLS REQUIRED)
   - Extract all files from this ZIP into any folder of your choice
     (for example: %LOCALAPPDATA%\VandoVolt).
   - Double-click VandoVolt.exe.
   - No administrator privileges (UAC) are required.
   - VandoVolt runs quietly in the Windows notification area (System Tray).

2. START WITH WINDOWS
   - Right-click any VandoVolt tray icon and enable "Start with Windows".
   - This adds a standard user-level entry under:
     HKCU\Software\Microsoft\Windows\CurrentVersion\Run\VandoVolt

3. HOW TO EXIT
   - Right-click any VandoVolt tray icon and click "Exit".

4. HOW TO REMOVE / UNINSTALL
   - First disable "Start with Windows" in the tray menu (if enabled).
   - Click "Exit" to close VandoVolt.
   - Delete VandoVolt.exe and the extracted folder.
   - Optionally delete %LOCALAPPDATA%\VandoVolt\config.ini to remove
     saved preferences.

5. INTEGRITY & CODE SIGNING NOTICE
   - VandoVolt.exe is currently NOT digitally signed (Authenticode).
     Windows SmartScreen may show an "Unknown publisher" prompt.
   - You can verify the ZIP file integrity in PowerShell using:
       Get-FileHash .\VandoVolt-v0.1.0-beta.2-windows-x64.zip -Algorithm SHA256
     and comparing the result against SHA256SUMS.txt from the same release.
   - Note: SHA-256 checksums verify file integrity against corruption,
     but do NOT replace a digital signature or guarantee publisher identity.

6. COMPATIBILITY & SYSTEM REQUIREMENTS
   - Supported OS: Windows 11 (x64 / x86_64).
   - Hardware-tested devices:
       * HyperX Cloud III Wireless
       * NZXT Lift Elite Wireless
   - Compatibility depends on implemented protocols (Bluetooth Battery
     Service, Logitech HID++ 2.0, XInput, passive Sony DualSense/DualShock 4,
     passive Nintendo Switch Pro/Joy-Con). Universal compatibility is NOT
     guaranteed.

========================================================================
PORTUGUES (BRASIL)
========================================================================

1. COMO EXECUTAR (SEM INSTALAR RUST OU VISUAL STUDIO)
   - Extraia todos os arquivos deste ZIP para qualquer pasta de sua
     preferencia (por exemplo: %LOCALAPPDATA%\VandoVolt).
   - Execute VandoVolt.exe com duplo clique.
   - Nao solicita privilegios administrativos (UAC).
   - O VandoVolt aparecera na area de notificacao do Windows (System Tray).

2. INICIAR COM O WINDOWS
   - Clique com o botao direito em qualquer icone do VandoVolt na bandeja
     e marque "Iniciar com o Windows".
   - Isso cria uma entrada padrao de usuario em:
     HKCU\Software\Microsoft\Windows\CurrentVersion\Run\VandoVolt

3. COMO ENCERRAR
   - Clique com o botao direito em qualquer icone do VandoVolt e clique
     em "Sair".

4. COMO REMOVER
   - Desmarque "Iniciar com o Windows" no menu da bandeja (se ativo).
   - Clique em "Sair" para fechar o aplicativo.
   - Exclua o arquivo VandoVolt.exe e a pasta extraida.
   - Opcionalmente, exclua %LOCALAPPDATA%\VandoVolt\config.ini para
     remover as preferencias salvas.

5. INTEGRIDADE E AVISO SOBRE ASSINATURA DIGITAL
   - O VandoVolt.exe atualmente NAO possui assinatura digital (Authenticode).
     O Windows SmartScreen pode exibir aviso de editor desconhecido.
   - Voce pode verificar a integridade do ZIP no PowerShell com:
       Get-FileHash .\VandoVolt-v0.1.0-beta.2-windows-x64.zip -Algorithm SHA256
     comparando o hash com o arquivo SHA256SUMS.txt da mesma release.
   - Importante: checksums SHA-256 verificam a integridade do arquivo,
     mas NAO substituem assinatura digital nem garantem autenticidade da origem.

6. COMPATIBILIDADE E REQUISITOS
   - Sistema operacional suportado: Windows 11 (x64 / x86_64).
   - Dispositivos realmente testados em hardware fisico:
       * HyperX Cloud III Wireless
       * NZXT Lift Elite Wireless
   - A compatibilidade depende dos protocolos implementados (Bluetooth
     Battery Service, Logitech HID++ 2.0, XInput, Sony DualSense/DualShock 4
     passivo e Nintendo Switch Pro/Joy-Con passivo). Nao ha garantia de
     compatibilidade universal.
