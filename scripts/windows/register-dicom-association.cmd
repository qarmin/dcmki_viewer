@echo off
rem Double-click helper: registers dcmki_viewer for DICOM files (current user).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0register-dicom-association.ps1" %*
pause
