IdeaPad installer icon

Inno Setup's SetupIconFile expects a Windows ICO file.

Place a converted 256x256 icon at:
  <repository>\icon.ico

The application icon is loaded from icon.png at build time.
The release script resizes icon.png to 256x256 before conversion.
