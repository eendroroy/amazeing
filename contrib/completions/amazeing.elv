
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
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
            cand -V 'Print version'
            cand --version 'Print version'
            cand gui 'Open the window (the default)'
            cand G 'Open the window (the default)'
            cand export 'Export a Maze as SVG, PNG or GIF, without opening a window'
            cand E 'Export a Maze as SVG, PNG or GIF, without opening a window'
            cand generate 'Generate a maze file, without opening a window'
            cand M 'Generate a maze file, without opening a window'
            cand solve 'Solve a maze file and print statistics, without opening a window'
            cand S 'Solve a maze file and print statistics, without opening a window'
            cand compare 'Compare generators or solvers over many seeded mazes'
            cand C 'Compare generators or solvers over many seeded mazes'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'amazeing;gui'= {
            cand -m 'Maze file to open'
            cand --maze 'Maze file to open'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;G'= {
            cand -m 'Maze file to open'
            cand --maze 'Maze file to open'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;export'= {
            cand -m 'Maze file path'
            cand --maze 'Maze file path'
            cand -o '.svg, .png or .gif file to write'
            cand --output '.svg, .png or .gif file to write'
            cand --frames 'Most frames of a GIF'
            cand -Z 'Drawing size'
            cand --zoom 'Drawing size'
            cand --start 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)'
            cand --end 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)'
            cand --solver 'Solver for the route'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;E'= {
            cand -m 'Maze file path'
            cand --maze 'Maze file path'
            cand -o '.svg, .png or .gif file to write'
            cand --output '.svg, .png or .gif file to write'
            cand --frames 'Most frames of a GIF'
            cand -Z 'Drawing size'
            cand --zoom 'Drawing size'
            cand --start 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)'
            cand --end 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)'
            cand --solver 'Solver for the route'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;generate'= {
            cand -o 'Maze file to write'
            cand --output 'Maze file to write'
            cand --shape 'triangle, square, rhombus, hexagon, octagon, octagon-square, brick, cairo or herringbone'
            cand --rows 'Rows of the area to cover'
            cand --cols 'Columns of the area to cover'
            cand --generator 'generator'
            cand --seed 'Repeat a maze: the same seed and settings give the same result'
            cand --mask 'PNG whose dark pixels give the maze its outline'
            cand --source 'Zero-based ROW,COL cell to grow from; may be repeated (default: the middle)'
            cand --destination 'Zero-based ROW,COL target for a-star and beam-search'
            cand --heuristic 'Guide for a-star and beam-search'
            cand --jumble 'Randomness added to a-star and beam-search'
            cand --weighting 'Cost direction for a-star'
            cand --extra-loops 'Open up to this many extra routes'
            cand --braid 'Percentage of dead ends to remove, adding loops'
            cand --sparse 'Percentage of open cells to take back from the ends of dead ends'
            cand --mix 'How often growing-tree and growing-forest extend their newest cell, in percent'
            cand --gif 'Also write an animated .gif of the generation'
            cand -Z 'Drawing size of the GIF'
            cand --zoom 'Drawing size of the GIF'
            cand --frames 'Most frames of the GIF'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;M'= {
            cand -o 'Maze file to write'
            cand --output 'Maze file to write'
            cand --shape 'triangle, square, rhombus, hexagon, octagon, octagon-square, brick, cairo or herringbone'
            cand --rows 'Rows of the area to cover'
            cand --cols 'Columns of the area to cover'
            cand --generator 'generator'
            cand --seed 'Repeat a maze: the same seed and settings give the same result'
            cand --mask 'PNG whose dark pixels give the maze its outline'
            cand --source 'Zero-based ROW,COL cell to grow from; may be repeated (default: the middle)'
            cand --destination 'Zero-based ROW,COL target for a-star and beam-search'
            cand --heuristic 'Guide for a-star and beam-search'
            cand --jumble 'Randomness added to a-star and beam-search'
            cand --weighting 'Cost direction for a-star'
            cand --extra-loops 'Open up to this many extra routes'
            cand --braid 'Percentage of dead ends to remove, adding loops'
            cand --sparse 'Percentage of open cells to take back from the ends of dead ends'
            cand --mix 'How often growing-tree and growing-forest extend their newest cell, in percent'
            cand --gif 'Also write an animated .gif of the generation'
            cand -Z 'Drawing size of the GIF'
            cand --zoom 'Drawing size of the GIF'
            cand --frames 'Most frames of the GIF'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;solve'= {
            cand -m 'Maze file to solve'
            cand --maze 'Maze file to solve'
            cand --start 'Zero-based ROW,COL cell to start from'
            cand --end 'Zero-based ROW,COL cell to reach'
            cand --solver 'solver'
            cand --heuristic 'Guide for greedy-best-first, beam-search, ida-star and the a-star variants'
            cand --weight 'How strongly weighted-a-star follows its guide, from 1 to 10'
            cand -o 'SVG file to write with the route drawn'
            cand --output 'SVG file to write with the route drawn'
            cand --heatmap 'Colour the SVG by visit order or by distance from --start'
            cand -Z 'Drawing size of the SVG'
            cand --zoom 'Drawing size of the SVG'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;S'= {
            cand -m 'Maze file to solve'
            cand --maze 'Maze file to solve'
            cand --start 'Zero-based ROW,COL cell to start from'
            cand --end 'Zero-based ROW,COL cell to reach'
            cand --solver 'solver'
            cand --heuristic 'Guide for greedy-best-first, beam-search, ida-star and the a-star variants'
            cand --weight 'How strongly weighted-a-star follows its guide, from 1 to 10'
            cand -o 'SVG file to write with the route drawn'
            cand --output 'SVG file to write with the route drawn'
            cand --heatmap 'Colour the SVG by visit order or by distance from --start'
            cand -Z 'Drawing size of the SVG'
            cand --zoom 'Drawing size of the SVG'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;compare'= {
            cand --shape 'Cell shape of the mazes'
            cand --rows 'Rows of the area each maze covers'
            cand --cols 'Columns of the area each maze covers'
            cand --generator 'Generators to compare, separated by commas (default: all that suit the shape)'
            cand --solver 'Solvers to run on every maze, separated by commas'
            cand --seeds 'How many seeds to average over'
            cand --first-seed 'The first seed; the rest follow it'
            cand --heuristic 'Guide for the generators and solvers that use one'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --csv 'Print comma-separated values'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;C'= {
            cand --shape 'Cell shape of the mazes'
            cand --rows 'Rows of the area each maze covers'
            cand --cols 'Columns of the area each maze covers'
            cand --generator 'Generators to compare, separated by commas (default: all that suit the shape)'
            cand --solver 'Solvers to run on every maze, separated by commas'
            cand --seeds 'How many seeds to average over'
            cand --first-seed 'The first seed; the rest follow it'
            cand --heuristic 'Guide for the generators and solvers that use one'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand --csv 'Print comma-separated values'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help (see more with ''--help'')'
            cand --help 'Print help (see more with ''--help'')'
        }
        &'amazeing;help'= {
            cand gui 'Open the window (the default)'
            cand export 'Export a Maze as SVG, PNG or GIF, without opening a window'
            cand generate 'Generate a maze file, without opening a window'
            cand solve 'Solve a maze file and print statistics, without opening a window'
            cand compare 'Compare generators or solvers over many seeded mazes'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'amazeing;help;gui'= {
        }
        &'amazeing;help;export'= {
        }
        &'amazeing;help;generate'= {
        }
        &'amazeing;help;solve'= {
        }
        &'amazeing;help;compare'= {
        }
        &'amazeing;help;help'= {
        }
    ]
    $completions[$command]
}
