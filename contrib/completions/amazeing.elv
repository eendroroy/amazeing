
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
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand -V 'Print version'
            cand --version 'Print version'
            cand build 'Open the window on Build'
            cand solve 'Open the window on Solve'
            cand generate 'Write a new maze file, without opening a window'
            cand report 'Solve a maze file and print statistics, without opening a window'
            cand export 'Draw a maze as SVG, PNG or GIF, without opening a window'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'amazeing;build'= {
            cand --shape 'A cell shape, such as square, hexagon or deltoidal'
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
            cand -h 'Print help'
            cand --help 'Print help'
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
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;generate'= {
            cand -o 'Maze file to write'
            cand --output 'Maze file to write'
            cand --shape 'A cell shape, such as square, hexagon or deltoidal'
            cand --rows 'Rows of the area to cover'
            cand --cols 'Columns of the area to cover'
            cand --generator 'generator'
            cand --seed 'Repeat a maze: the same seed and settings give the same result'
            cand --mask 'Cut the grid to the dark parts of a picture (PNG, JPEG or WebP)'
            cand --map 'Make the maze from a picture of a map (PNG, JPEG or WebP): its streets, water and parks'
            cand --osm-bbox 'Make the maze from OpenStreetMap''s streets, water and parks in an area, given as south,west,north,east in degrees (at most 0.25° a side); needs the network'
            cand --osm-place 'Like --osm-bbox, for the place OpenStreetMap''s search finds first (its middle, at most 0.25° a side)'
            cand --map-kind 'What the map becomes'
            cand --road-style 'The colours the map draws its roads in'
            cand --road-color 'A road colour as #rrggbb, in place of the style; repeat for more'
            cand --tolerance 'How far, in RGB, a pixel may be from a road colour'
            cand --coverage 'The share of a cell, in percent, that must be road'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --no-water 'Leave water out of the streets'
            cand --no-parks 'Leave parks out of the streets'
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
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;export'= {
            cand -o '.svg, .png or .gif file to write'
            cand --output '.svg, .png or .gif file to write'
            cand --wall-width 'How thick thin walls are, in pixels: 0.5 to 10'
            cand --effects 'Effects to draw into a GIF, comma-separated: torch, ripple (as colour), trail, reveal, flow, frontier, backtrack, beacon, calm; pop moves cells and is left out'
            cand --strength 'How far the effects reach and how strong they are: 0.5 to 2.0'
            cand --start 'Zero-based ROW,COL cell to start from'
            cand --goal 'Zero-based ROW,COL cell to reach'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --thin-walls 'Draw passages as cells and walls as lines between them'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;help'= {
            cand build 'Open the window on Build'
            cand solve 'Open the window on Solve'
            cand generate 'Write a new maze file, without opening a window'
            cand report 'Solve a maze file and print statistics, without opening a window'
            cand export 'Draw a maze as SVG, PNG or GIF, without opening a window'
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
        &'amazeing;help;help'= {
        }
    ]
    $completions[$command]
}
