# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_amazeing_global_optspecs
    string join \n C/colors= P/show-perimeter h/help V/version
end

function __fish_amazeing_needs_command
    # Figure out if the current invocation already has a command.
    set -l cmd (commandline -opc)
    set -e cmd[1]
    argparse -s (__fish_amazeing_global_optspecs) -- $cmd 2>/dev/null
    or return
    if set -q argv[1]
        # Also print the command, so this can be used to figure out what it is.
        echo $argv[1]
        return 1
    end
    return 0
end

function __fish_amazeing_using_subcommand
    set -l cmd (__fish_amazeing_needs_command)
    test -z "$cmd"
    and return 1
    contains -- $cmd[1] $argv
end

complete -c amazeing -n "__fish_amazeing_needs_command" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_needs_command" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_needs_command" -s V -l version -d 'Print version'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "gui" -d 'Open the window (the default)'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "G" -d 'Open the window (the default)'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "export" -d 'Export a Maze as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "E" -d 'Export a Maze as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c amazeing -n "__fish_amazeing_using_subcommand gui" -s m -l maze -d 'Maze file to open' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand gui" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand gui" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand gui" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand G" -s m -l maze -d 'Maze file to open' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand G" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand G" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand G" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s m -l maze -d 'Maze file path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s o -l output -d 'SVG file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s Z -l zoom -d 'Drawing size' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l start -d 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l end -d 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s m -l maze -d 'Maze file path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s o -l output -d 'SVG file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s Z -l zoom -d 'Drawing size' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -l start -d 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -l end -d 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export help" -f -a "gui" -d 'Open the window (the default)'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export help" -f -a "export" -d 'Export a Maze as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
