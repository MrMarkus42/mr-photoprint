# Mr. PhotoPrint – User guide

[Deutsche Version](ANLEITUNG.md)

- [Installing](#installing)
- [Installing on a Mac](#installing-on-a-mac)
- [Four steps to your prints](#four-steps-to-your-prints)
- [Presets](#presets)
- [Fitting photos](#fitting-photos)
- [Several photos per sheet](#several-photos-per-sheet)
- [Paper type and print quality](#paper-type-and-print-quality)
- [Improving pictures](#improving-pictures)
- [Date or text on the photo](#date-or-text-on-the-photo)
- [Own settings for single photos](#own-settings-for-single-photos)
- [Undo](#undo)
- [Saving as JPEG files](#saving-as-jpeg-files)
- [Keyboard and mouse](#keyboard-and-mouse)
- [Updates](#updates)
- [Language and appearance](#language-and-appearance)
- [FAQ](#faq)

## Installing

1. Download `MrPhotoPrint-Setup-….exe` from the
   [release page](https://github.com/MrMarkus42/mr-photoprint/releases/latest) and run it.
2. **"Install for me only"** needs no administrator rights – recommended.
   **"Install for all users"** installs into `C:\Program Files` and asks for administrator rights.
3. Done – Mr. PhotoPrint is in the Start menu.

> **Windows SmartScreen:** on first start Windows may say "Windows protected your PC" because the
> program has no paid publisher certificate (yet). Click **"More info" → "Run anyway"**. To be
> sure, check the file first as described under [Security](../SECURITY.md#verifying-downloads).

**Without installing:** unzip `MrPhotoPrint-…-portable.zip` and start `MrPhotoPrint.exe`. The
portable version announces new versions but does not install them itself.

**Uninstalling:** Windows Settings → Apps → Mr. PhotoPrint → Uninstall. Your settings stay in
`%APPDATA%\Mr. PhotoPrint` and can be deleted there.

## Installing on a Mac

For Macs with Apple silicon (M1 or newer) and macOS 12 or newer.

1. Download `MrPhotoPrint-…-macos-arm64.dmg`, open it and drag **Mr. PhotoPrint** into **Applications**.
2. Start it. macOS says that Apple could not check the program, because it has no paid Apple
   signature. Click **Done**.
3. Open **System Settings → Privacy & Security**, scroll down and click **Open Anyway**. This is
   needed only once; later updates start without it.

Updates replace the program by themselves if it is in **Applications** and you may write there. There
is no installer and nothing to unpack.

Differences from Windows: the gear icon opens the printer settings of macOS, because there is no
driver window. Paper, borderless, paper type, source and quality are chosen in the program itself.
Printers are asked through CUPS, the printing system of macOS. **Cmd** takes the place of **Ctrl**.

## Four steps to your prints

1. **Add photos** – drag photos or whole folders into the window, or use "Add photos" /
   "Add folder" at the top. Subfolders are included.
2. **Choose printer and paper** – the printer at the top, then a **preset** on the right
   (e.g. "10×15 borderless") or the paper and how the photo is fitted.
3. **Check the preview** – on the right you see each sheet exactly as it will be printed; browse
   with `‹ ›`. **Move the crop** by dragging the photo in the preview; double-click resets it.
4. **Print** – the button shows how many sheets it will be. You can pause or stop while printing.
   Printed photos are removed from the list (can be switched off).

> **Tip:** print a single photo first and check it, then the whole batch.

## Presets

| Preset | Paper | Fit | Per sheet | Borderless |
|---|---|---|---|---|
| 10×15 borderless | 10 × 15 cm (4 × 6 in) | Fill | 1 | yes |
| 13×18 borderless | 13 × 18 cm (5 × 7 in) | Fill | 1 | yes |
| A4 whole photo | A4 | Fit | 1 | no |
| 4 on A4 | A4 | Fill | 2 × 2 | no |
| Contact sheet | A4 | Fit | 3 × 4 | no |

The paper is looked up by its size in your printer's own list. If the printer doesn't know the
size, the paper stays as it is and you get a note.

**Own presets:** set everything the way you need it and choose **"Own presets: save and manage …"** at
the bottom of the preset list. Once saved, your preset appears below the built-in ones. It holds all
settings except the printer and the target folder. The same window lets you rename and delete presets,
or replace one by saving under its name. On another printer the paper is looked up by its size; choose
paper type and paper source again there.

**Borderless** is set up the way your printer wants it: Epson printers have their own paper
source for it (e.g. "Rear Paper Feed – Borderless"), Canon and HP their own borderless paper
sizes. The photo then reaches 1 mm past the edge so even slightly skewed paper gets no white line.
If the printer still keeps an edge, the program says so – choosing your photo paper under
**Paper type** usually helps.

## Paper type and print quality

The **paper type** (e.g. "Epson Premium Glossy") tells the printer what it prints on. On photo
printers it has the biggest effect on ink amount, speed and quality – always choose your photo
paper. The list comes straight from your printer driver.

The **print quality** (Draft … High) is passed to the driver as well, e.g. as a finer resolution.
What the driver makes of it is up to the driver.

Everything else the driver offers is set via the **gear icon** at the top (printer properties).
Mr. PhotoPrint remembers these settings for each printer.

## Fitting photos

| Mode | Result |
|---|---|
| **Fill** | The photo covers the whole sheet; whatever sticks out is cropped. The crop can be moved in the preview. |
| **Fit** | The whole photo is visible; there may be a white border on two sides. |
| **Shrink** | Like Fit, but small photos are not enlarged. |
| **Actual** | The photo is printed at its stored size. |
| **Zoom** | A fixed percentage ("All settings" → Page layout). |

**Turn automatically:** a landscape photo on portrait paper is turned by 90°.
**Paper "Auto":** the sheet is turned to portrait or landscape for each photo.

**"blurry?"** appears when a photo gets fewer than 150 pixels per inch on paper. Smaller paper,
"Fit" instead of "Fill", or several photos per sheet help.

## Several photos per sheet

Choose 1, 2, 4, 6, 9 or 12 under "Photos per sheet" – or any number of columns and rows, the gap,
frames and cut marks under **All settings → Several photos per sheet**. With "Start each photo on
a new sheet", copies of the same photo end up together on one sheet.

## Improving pictures

Open **"Improve picture, date and text"** on the right:

- **Automatic** measures each photo and uses its full range from dark to bright. Good for flat or dark
  photos.
- **Brightness**, **contrast** and **saturation** have sliders, which also work on top of "Automatic".
  Saturation all the way to the left gives a black and white picture.

The preview shows the result at once. Only prints and saved picture files are changed, your photos stay
as they are. For single photos: select them → **"Own settings" → "Picture and text"**.

## Date or text on the photo

In the same place you choose what is printed into a corner of the photo:

- **Date:** the day the photo was taken, as stored by the camera. Photos without one (e.g. from
  messengers) get no date; the program shows how many there are.
- **File name:** without its ending.
- **Text:** your own text, up to 120 characters.

Corner, colour and size can be chosen. A soft shadow keeps the text readable on bright and dark photos,
and a long text is printed smaller so that it fits. At first everything is switched off.

## Own settings for single photos

Select photos (click, Ctrl+click, Shift+click) and choose **"Own settings"** – or simply
double-click a photo. These photos get their own paper, copies, rotation, fitting and so on, and
are marked "own settings". "Reset" removes them again.

## Undo

`Ctrl` + `Z` (Mac: `Cmd` + `Z`) or the arrow at the top takes back the last step: settings, removed
photos, moved crops, deleted presets. `Ctrl` + `Y` (Mac: `Cmd` + `Shift` + `Z`) brings it back. A print
can't be undone: photos that were removed from the list after printing don't return. The steps are
forgotten when the program is closed.

## Saving as JPEG files

Choose the printer **"Save as JPEG files"** at the top. Each sheet is saved as a picture file –
ideal for trying things out without paper, or for a photo service. Folder and resolution are set
under **All settings → Margins and output**.

## Keyboard and mouse

| Key / action | Effect |
|---|---|
| `F1` | Help |
| `Ctrl` + `A` | Select all photos |
| `Ctrl` + `Z` | Undo |
| `Ctrl` + `Y` (Mac: `Cmd` + `Shift` + `Z`) | Redo |
| `Del` | Remove the selected photos from the list |
| `Esc` | Clear the selection |
| `Ctrl`/`Shift` + click | Select several photos |
| Double-click a photo | Own settings |
| Right-click a photo | Turn, move, open folder … |
| Click the circle | Include or exclude a photo |
| Drag in the preview | Move the crop (double-click: reset) |

## Updates

On first start Mr. PhotoPrint asks whether it may look for new versions. Under
**Settings → Program → Updates** you choose:

- **Check for updates:** every start, daily, weekly or never.
- **When a new version is out:** just let me know · download and offer to install · install
  automatically when closing.
- **Check now** checks right away.

Every update is **digitally signed** and checked before it is installed – a changed or foreign
file is refused. For an installation "for all users" Windows asks for permission (User Account
Control). Afterwards the program restarts by itself.

Only the list of versions is fetched from GitHub – no data about you, your PC or your photos is
sent.

## Language and appearance

**Settings → Program:** Deutsch, English or "Windows" (follows the language of Windows); dark or
light theme (also via the sun/moon icon at the top right).

## FAQ

**HEIC photos from an iPhone don't open.**
Install the free "HEIF Image Extensions" and "HEVC Video Extensions" from the Microsoft Store. For
AVIF: "AV1 Video Extension", for camera RAW: "Raw Image Extension".

**There is still a white strip at the edge despite "Borderless".**
Look for the note below the preview. Choose your photo paper under "Paper type"; some printers
can't print certain sizes (often A4) borderless. "10 × 15" photo paper usually measures
10.2 × 15.2 cm (4 × 6 in) – that's expected.

**A photo is upside down.**
Mr. PhotoPrint follows the orientation the camera stored in the photo. Right-click → "Turn by 90°"
fixes single photos.

**Where are my settings?**
In `%APPDATA%\Mr. PhotoPrint`. Under "All settings" you can export them and import them on another
PC.

**Something doesn't work.**
Settings → Program → "Report a problem …" opens a prepared form on GitHub. The log
(`mrphotoprint.log`, button "Open log folder") helps to find the cause – please look through it
before attaching it.
