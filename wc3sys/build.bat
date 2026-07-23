@echo off
setlocal
cd /d "%~dp0"
set "PATH=C:\msys64\mingw32\bin;%PATH%"
set "RUSTFLAGS=-Awarnings"
cargo build --target i686-pc-windows-gnu
if errorlevel 1 exit /b %errorlevel%
copy /Y "target\i686-pc-windows-gnu\debug\wc3sys.dll" "D:\AgentCoding\WC3Extender\deploy\wc3extender\wc3sys.dll"
copy /Y "third_party\lua53\bin\lua53.dll" "D:\AgentCoding\WC3Extender\deploy\wc3extender\lua53.dll"
