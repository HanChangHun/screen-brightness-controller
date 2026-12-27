# Screen Bright Controller

Dim one monitor or several from the Windows tray. The app adjusts GPU gamma, so HDR and display drivers can limit the effect.

[Download for Windows x64](https://github.com/HanChangHun/screen-brightness-controller/releases/latest) · [한국어](README.ko.md)

![Adjust one display, link both and restore the original gamma. The monitors are simulated.](docs/display-controls.gif)

## Get started

1. Run the unsigned setup file. If WebView2 is missing, setup needs internet access.
2. Click the tray icon. Clear **Link displays** to adjust monitors separately. Higher values darken the screen.
3. Click **↺ Restore original** to reset the displays. Closing the popup keeps dimming active.

Choose **Restore and quit** before changing monitors or running an installer. Before uninstalling, also turn off **Start with Windows**.

**Using v0.6.7 or earlier?** The old updater rejects the renamed repository’s URLs. When a newer release is available, install it manually once.

[Usage and recovery](docs/USAGE.md) · [Build and release](docs/RELEASING.md) · [Manual checks](MANUAL_TESTS.md)
