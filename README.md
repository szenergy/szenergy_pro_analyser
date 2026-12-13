![Banner](./banner.jpg)

# SZenergy Pro Analyser

A fast telemetry and lap analysis tool that runs in your browser. Open log files from the car, split them into laps, and compare channels lap by lap on interactive graphs and a track map.

All processing happens on your own device: files are never uploaded anywhere. The app can be installed as a PWA desktop app and keeps working offline.

## Opening data

- **Supported files:** CSV, Excel (`.xlsx`, `.xls`) and NI TDMS (`.tdms`). Open them from **File → Open File...**, **Recent Files**, or by dropping them onto the window.
- **Import wizard:** pick which columns hold the lap number, lap time and lap distance; the app suggests them automatically.
  - **Lapless data:** files without lap information can be loaded as one continuous recording.
  - **Files without a header row:** detected automatically; you can name the columns yourself.
  - **Gap filtering:** set how large a jump in time or distance counts as a gap in the data.

## Comparing laps

- **Sidebar:** lists every loaded file and its laps, plus all channels.
  - Click to toggle a lap or channel; drag or Shift-click to select a range.
  - Each lap gets its own color.
  - Search boxes filter laps and channels. The selected-count button shows only what you've selected.
- **Two views:**
  - **By Channel:** one graph per channel, with all selected laps overlaid.
  - **By Lap:** one graph per lap, with the selected channels stacked together and optionally normalized.
- **X axis:** plot against lap time or lap distance.
- **Graph controls:**
  - Zoom with the mouse wheel, or by dragging a box. Zoom the Y axis by scrolling over it. Auto-Range resets the view.
  - Toggle grids and gap display.
  - A cursor reads out values at a point across all graphs.
  - The legend can sit above the graph or on it, and lap names in the legend can be renamed.
- **Rendering:** smooth GPU-accelerated drawing, even for files with hundreds of thousands of samples.

## Channel groups

Different files often name the same signal differently (`Speed`, `speed_kmh`, ...). A **channel group** combines them under one name and unit, so they line up across files.

- Members are ordered by priority: the first one present in a file is used.
- Lap Number, Lap Time and Lap Distance are built-in groups the importer uses to find laps.
- Manage groups under **Edit → Manage Channel Groups...**.

## Track maps

- Import a track outline from CSV/Excel (X, Y and optional distance columns) or JSON, then give it a name and color.
- The **Track Map** tab shows where each selected lap was at the cursor position.
- Rotate the map to match how you picture the track.
- Export maps as JSON to share them.

## Settings and workspace

- Light, dark or system theme, plus anti-aliasing and data-gap options under **View**.
- Your settings, channel groups, remembered imports and track maps are kept between visits; **Recent Files** reopens files you used before.
- **Export / Import Configuration** moves your channel groups to another computer or teammate.

---

Created by **SZEnergy Team** for Shell Eco Marathon

- **Váradi Marcell** (varma02@GitHub)

This project is licensed under the [MIT License](LICENSE).
