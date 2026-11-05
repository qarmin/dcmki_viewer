@echo off
rem Double-click helper: removes the dcmki_viewer DICOM association.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0register-dicom-association.ps1" -Unregister %*
pause
