
use builtin;
use str;

set edit:completion:arg-completer[amazeing] = {|@words|
    fn spaces {|n|
        builtin:repeat $n ' ' | str:join ''
    }
    fn cand {|text desc|
        edit:complex-candidate $text &display=$text' '(spaces (- 14 (wcswidth $text)))$desc
    }
    var command = 'amazeing'
    for word $words[1..-1] {
        if (str:has-prefix $word '-') {
            break
        }
        set command = $command';'$word
    }
    var completions = [
        &'amazeing'= {
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand -V 'Print version'
            cand --version 'Print version'
            cand build 'Open the window on Build'
            cand solve 'Open the window on Solve'
            cand generate 'Write a new maze file, without opening a window'
            cand report 'Solve a maze file and print statistics, without opening a window'
            cand export 'Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map, without opening a window'
            cand list 'List the shapes, generators, solvers or themes, with what each is'
            cand theme-preview 'Draw a theme preview as SVG, without opening a window'
            cand shape-preview 'Draw a shape preview as SVG, without opening a window'
            cand maze-preview 'Draw a maze preview as SVG, without opening a window'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'amazeing;build'= {
            cand --shape 'A cell shape, such as square, hexagon or deltoidal'
            cand --wrap 'Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle'
            cand --weave 'Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)'
            cand --floors 'Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)'
            cand --outline 'Cut the grid to a built-in shape (flat grids of one floor)'
            cand --text 'Cut the grid to these letters, at most 24 (flat grids of one floor)'
            cand --symmetry 'Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids of one floor; not every shape can)'
            cand --stairs 'Stairs between each floor and the next'
            cand --rows 'Rows of the area to cover'
            cand --cols 'Columns of the area to cover'
            cand --generator 'generator'
            cand --seed 'Repeat a maze: the same seed and settings give the same result'
            cand --start 'Zero-based ROW,COL cell to start from; with --goal, the maze is made at once (needs --rows and --cols)'
            cand --goal 'Zero-based ROW,COL cell to reach'
            cand --routes 'Routes between start and goal besides the first, at most this many'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --watch 'Watch the maze being made'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;solve'= {
            cand --start 'Zero-based ROW,COL cell to start from'
            cand --goal 'Zero-based ROW,COL cell to reach'
            cand --solver 'Solvers, separated by commas: the first is the chosen one, up to eight more are compared'
            cand --heuristic 'Heuristics, separated by commas, one for each solver in the order of --solver (a solver that uses none ignores its own); the last one given repeats [default: auto]'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --watch 'Watch the run'
            cand --stats 'Open the statistics window'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;generate'= {
            cand -o 'Maze file to write'
            cand --output 'Maze file to write'
            cand --shape 'A cell shape, such as square, hexagon or deltoidal'
            cand --wrap 'Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle'
            cand --weave 'Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)'
            cand --floors 'Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)'
            cand --outline 'Cut the grid to a built-in shape (flat grids of one floor)'
            cand --text 'Cut the grid to these letters, at most 24 (flat grids of one floor)'
            cand --symmetry 'Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids of one floor; not every shape can)'
            cand --stairs 'Stairs between each floor and the next'
            cand --rows 'Rows of the area to cover'
            cand --cols 'Columns of the area to cover'
            cand --generator 'generator'
            cand --seed 'Repeat a maze: the same seed and settings give the same result'
            cand --difficulty 'Try up to 32 seeds, from --seed on, for a maze of this difficulty, walked from the middle to the farthest cell'
            cand --count 'Mazes to make, from --seed on, one seed each; more than one needs a .pdf --output'
            cand --paper 'Paper size of a .pdf output'
            cand --per-page 'Mazes across and down each page of a .pdf output, as COLSxROWS (1 to 6 each)'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --solution 'Add pages with each maze''s route from start to goal after the mazes of a .pdf output'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;report'= {
            cand --start 'start'
            cand --goal 'goal'
            cand --solver 'solver'
            cand --heuristic 'Heuristic for a solver that uses one'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --json 'Print JSON: one object with every figure'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;export'= {
            cand -o '.svg, .png, .gif or .pdf file to write, or .txt for a micromouse map'
            cand --output '.svg, .png, .gif or .pdf file to write, or .txt for a micromouse map'
            cand --wall-width 'How thick thin walls are, in pixels: 0.5 to 10'
            cand --effects 'Effects to draw into a GIF, comma-separated: torch, ripple (as colour), trail, reveal, flow, frontier, backtrack, beacon, calm; pop moves cells and is left out'
            cand --strength 'How far the effects reach and how strong they are: 0.5 to 2.0'
            cand --start 'Zero-based ROW,COL cell to start from'
            cand --goal 'Zero-based ROW,COL cell to reach'
            cand --paper 'Paper size of a .pdf output'
            cand --per-page 'Mazes across and down each page of a .pdf output, as COLSxROWS (1 to 6 each)'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --thin-walls 'Draw passages as cells and walls as lines between them'
            cand --walls-only 'Draw only walls, using the passage cell colors'
            cand --no-seam-marks 'Leave out the bars that mark passages across a wrapped grid''s joined edges'
            cand --solution 'Add pages with each maze''s route from start to goal after the mazes of a .pdf output'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;list'= {
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --json 'Print JSON: an array of objects'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;theme-preview'= {
            cand -o 'With FILE, the SVG to write; without it, the folder [default: docs/assets/themes]'
            cand --output 'With FILE, the SVG to write; without it, the folder [default: docs/assets/themes]'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --here 'Write into the current folder instead'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;shape-preview'= {
            cand -o 'With SHAPE, the SVG to write; without it, the folder [default: docs/assets/shapes]'
            cand --output 'With SHAPE, the SVG to write; without it, the folder [default: docs/assets/shapes]'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --here 'Write into the current folder instead'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;maze-preview'= {
            cand -o 'With MAZE, the SVG to write; without it, the folder [default: docs/assets/mazes]'
            cand --output 'With MAZE, the SVG to write; without it, the folder [default: docs/assets/mazes]'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --here 'Write into the current folder instead'
            cand -q 'Print no notes, and no seed after `generate`; errors still show'
            cand --quiet 'Print no notes, and no seed after `generate`; errors still show'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;help'= {
            cand build 'Open the window on Build'
            cand solve 'Open the window on Solve'
            cand generate 'Write a new maze file, without opening a window'
            cand report 'Solve a maze file and print statistics, without opening a window'
            cand export 'Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map, without opening a window'
            cand list 'List the shapes, generators, solvers or themes, with what each is'
            cand theme-preview 'Draw a theme preview as SVG, without opening a window'
            cand shape-preview 'Draw a shape preview as SVG, without opening a window'
            cand maze-preview 'Draw a maze preview as SVG, without opening a window'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'amazeing;help;build'= {
        }
        &'amazeing;help;solve'= {
        }
        &'amazeing;help;generate'= {
        }
        &'amazeing;help;report'= {
        }
        &'amazeing;help;export'= {
        }
        &'amazeing;help;list'= {
        }
        &'amazeing;help;theme-preview'= {
        }
        &'amazeing;help;shape-preview'= {
        }
        &'amazeing;help;maze-preview'= {
        }
        &'amazeing;help;help'= {
        }
    ]
    $completions[$command]
}
