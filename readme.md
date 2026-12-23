# metro-loop

## Play

Play in your browser (or download the game) at https://jmmut.itch.io/metro-loop.

Please buy the game to support me!

## Compiling and running this project

Clone this repo, then [Install rust](https://www.rust-lang.org/tools/install), then do `cargo run --release`.

If that fails, you might need some system packages. If you're on linux, see how [the CI code](.github/workflows/release.yml) installs the dependencies. Look for `apt-get install`.

## Ideas for improvements

### Major

- [/] question mark icon for explanations/tutorial
- [x] draw ghosts for right click dragging
- [x] animation
  - [x] lightness = sin(t) or circling movement for unsatisfied constraints when hovering on the right panel
    - [x] stations and bridges
    - [x] unlinked rails
    - can't animate missing blocks, can I?
  - [x] lightness = sin(t) or lightness wave when puzzle is solved
- [x] options screen
  - [x] should add a slider for the volume?
  - [-] a checkbox for enabling disabling sound?
  - [ ] choose language
- [x] another row of levels showing strategies (>-<, ^>)
- [x] campaign visualization screen.
  - [-] button for previous level? redundant?
- [x] add button for resetting level
- [ ] diagonal constraint
- [x] rail user constraint (clickable corners)
- [x] split blockages and stations
- [x] update to macroquad 0.4 could reduce cpu usage in linux
- [ ] level editor
- [/] sound
  - [ ] better sounds
  - [ ] longer music
  - [ ] better sound balance. Higher music, lower effects.
- [ ] center grid and panel on extreme aspect ratios

### Acid reskin

- [x] main menu
  - [ ] don't restart the julia rendering
- [/] play
  - [/] grid
    - [/] active blocks bands
      - [ ] antialias in bands
      - [ ] fix horizontal artifacts
  - [ ] buttons
  - [ ] satisfaction (blocked by ebi)
- [/] level selection
  - [ ] get images
  - [ ] get japanese image
  - [ ] store progress in all levels
- [ ] options (blocked by ebi?)
- [ ] help

### Minor

- [/] Select difficulty (should have easy/medium/hard?)
- [ ] rendering details
  - [x] make constraint icons scale smoothly
  - [-] triangles should not have direction when inside constraints on unconnected rails. (decided to keep same icon for incorrect rails)
  - [ ] textures for + and -
- [-] move NEXT below SOLVED and above RESTART, move CAMPAIGN to bottom center. (moved NEXT rightwards of level name)

- [x] fix hover
- [x] music off by default
- [x] in level selector, subtitle in a text box, not tooltip
- [-] separate the menu button out in a subpanel (would take too much space?)
- [ ] contrasting font for the title?

## other ideas

- [ ] meta puzzle: the level selector is a puzzle too
- [ ] toroidal levels
- [ ] use spiral shader on a grid


## Unsolved problems

- [/] didn't see level was solved
- [x] name for bridges (ui is not clear, icons don't explain anything) (new name "cut")

## Bugs

- when pressing "options", the button in the same position stays highlighted in phones

