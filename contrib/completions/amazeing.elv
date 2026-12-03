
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
            cand export 'Export a Maze as SVG, without opening a window'
            cand E 'Export a Maze as SVG, without opening a window'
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
            cand -o 'SVG file to write'
            cand --output 'SVG file to write'
            cand -Z 'Drawing size'
            cand --zoom 'Drawing size'
            cand --start 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)'
            cand --end 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)'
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
            cand -o 'SVG file to write'
            cand --output 'SVG file to write'
            cand -Z 'Drawing size'
            cand --zoom 'Drawing size'
            cand --start 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)'
            cand --end 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)'
            cand -C 'Color file (.toml) path'
            cand --colors 'Color file (.toml) path'
            cand -P 'Draw maze bound (perimeter)'
            cand --show-perimeter 'Draw maze bound (perimeter)'
            cand -h 'Print help'
            cand --help 'Print help'
        }
        &'amazeing;help'= {
            cand gui 'Open the window (the default)'
            cand export 'Export a Maze as SVG, without opening a window'
            cand help 'Print this message or the help of the given subcommand(s)'
        }
        &'amazeing;help;gui'= {
        }
        &'amazeing;help;export'= {
        }
        &'amazeing;help;help'= {
        }
    ]
    $completions[$command]
}
