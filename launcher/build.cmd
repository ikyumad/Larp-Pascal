@echo off
rem Compila "..\Larp Pascal.exe" com o csc.exe do .NET Framework 4 (vem com o Windows).
setlocal
set "FW=%WINDIR%\Microsoft.NET\Framework64\v4.0.30319"
set "WPF=%FW%\WPF"
"%FW%\csc.exe" /nologo /target:winexe /platform:x64 /optimize+ /codepage:65001 /win32icon:"%~dp0larp-pascal.ico" /resource:"%~dp0larp-pascal.ico",larp-navi.ico /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:System.Xaml.dll /r:"%WPF%\WindowsBase.dll" /r:"%WPF%\PresentationCore.dll" /r:"%WPF%\PresentationFramework.dll" /out:"%~dp0..\Larp Pascal.exe" "%~dp0LarpPascal.cs" "%~dp0LarpPascalCore.cs"
exit /b %errorlevel%
