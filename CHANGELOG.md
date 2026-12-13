# Change Log

All notable changes to the "4-colours" extension will be documented in this file.

Check [Keep a Changelog](http://keepachangelog.com/) for recommendations on how to structure this file.

## [1.2.1] - 2026-12-13

- README: new screenshots of the 1.2.0 colours
- README: replaced retired shields.io marketplace badges

## [1.2.0] - 2026-12-13

- Terminal: distinct bright ANSI colours; bright black is now readable on the background
- Explorer/lists: hovered items are now distinguishable from the selected item
- Keyboard focus ring is now visible (yellow)
- Invalid code is shown in red and underlined; deprecated code is struck through
- Theme file: removed trailing comma
- package.json: corrected repository type, added bugs and homepage links
- Screenshots excluded from the packaged extension
- Palette: replaced leftover Monokai colours (diff, find-in-files, markdown images, JSON strings) with theme colours
- Git decorations: added/untracked green, modified orange, deleted red, conflicts magenta
- `true`/`false`/`null` now orange, like numbers
- Themed panels, menus, buttons, badges, scrollbars, hover/suggest/peek widgets, line numbers and indent guides
- Bracket pair colours and semantic highlighting enabled
- Operators (`=`, `+`, `&&`...) are no longer bold; word operators (`new`, `typeof`, `in`) stay bold
- Type names (interfaces, type aliases) are green like classes
- Markdown: links, quotes and code-fence languages are coloured
- Errors/warnings/info use theme red/orange/blue; find matches use orange
- Subtle current-line highlight, softer diff backgrounds, yellow terminal cursor
- Strings are brighter (`#e540d2`) for better contrast
- Parameters are a soft yellow where declared and plain where used; Python `self`/`cls` and keyword arguments are not yellow (no longer the same orange as numbers); classes and types are blue (no longer the same green as functions); `this`/`self` are red
- Less bold: parameters, library functions/types/constants, HTML tags and markdown inline code are now regular weight

## Earlier versions

- Initial release
