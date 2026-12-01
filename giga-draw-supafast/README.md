# Color Studio

A small Windows drawing app written in Rust. Pick from 24 colors, draw with the pencil, pen, or paint brush, erase, undo, and save your canvas as a bitmap image. Turn smooth strokes on or off, adjust tip size with the slider, and choose Light, Night, or Candy interface themes.

## Run

Open `target\release\giga-draw-supafast.exe`, or build it from this project with:

```powershell
cargo build --release
```

The app supports Ctrl+Z to undo, Ctrl+S to save, and Delete to clear the canvas. Saved drawings use the BMP image format.
