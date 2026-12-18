# Dcmki viewer

Simple DICOM viewer for quickly previewing DICOM files. 

It is designed to be a lightweight and portable tool that allows you to quickly check the contents of DICOM files, including images and PDFs, as well as inspect DICOM tags, without the need to install costly software.

<div align="center"><img src="https://github.com/user-attachments/assets/a91fa997-28f7-466d-87d5-2b6033536f1c" alt="img" /></div>
     

## Frontends

The viewer is written twice over one library: the Slint application (`cargo run -- <file or directory>`, the default) and an experimental one on the [zelazo](https://github.com/qarmin/zelazo) GUI framework (`cd zelazo_gui && cargo run -- <file or directory>`). `just compare` puts their screens side by side in data_storer.

## Opening DICOM files with a double click (Windows)

Run the bundled script once - it writes a per-user association, so no administrator
rights are needed:

```
powershell -ExecutionPolicy Bypass -File scripts\windows\register-dicom-association.ps1
```

or just double-click `scripts\windows\register-dicom-association.cmd`. The script finds
`dcmki_viewer.exe` next to itself or in the usual build output directories; pass
`-ExePath "C:\path\to\dcmki_viewer.exe"` to point it somewhere else.

It registers `.dcm`, adds the viewer to the *Open with* list, and adds context-menu
entries for any file (PACS exports often have no extension) and for folders. If another
program already owns `.dcm`, Windows guards that choice and you have to pick the viewer
once through *Open with -> Choose another app -> Always use this app*.

Undo with `-Unregister` (or `unregister-dicom-association.cmd`).

## License

MIT

---

> **Note:** this project was developed with AI assistance (GitHub Copilot / Claude).

## Documentation

- [`docs/DECISIONS.md`](docs/DECISIONS.md)
- [`docs/TODO.md`](docs/TODO.md)
