# Theme samples

Files for checking the 4 Colours theme. Not included in the published extension (see `.vscodeignore`).

1. Press **F5** in the repo to open the Extension Development Host.
2. In that window, open this `samples` folder and select **4-Colours** (`Ctrl+K Ctrl+T`).
3. Each file has comments saying what colour to expect.
4. To check what a token is coloured by: **Developer: Inspect Editor Tokens and Scopes**.

Deliberate problems, to see error and warning colours:

- `sample.ts`: a type error (red).
- `sample.json`: a duplicate key (orange warning).
- `sample.css`: an empty rule (orange warning).

Other things to try:

- Git colours: edit a file here, add a new file, delete one, then look at the Explorer and the Source Control diff. Undo with `git checkout -- samples` and `git clean -fd samples`.
- Terminal: `git log --oneline --graph --color`, `git status`, `ls --color` (Git Bash).
- Whitespace and rulers: set `"editor.renderWhitespace": "all"` and `"editor.rulers": [80]`.
