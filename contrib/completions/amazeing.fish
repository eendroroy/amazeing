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
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "export" -d 'Export a Maze as SVG, PNG or GIF, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "E" -d 'Export a Maze as SVG, PNG or GIF, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "generate" -d 'Generate a maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "M" -d 'Generate a maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "solve" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "S" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "compare" -d 'Compare generators or solvers over many seeded mazes'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "C" -d 'Compare generators or solvers over many seeded mazes'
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
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s o -l output -d '.svg, .png or .gif file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l frames -d 'Most frames of a GIF' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s Z -l zoom -d 'Drawing size' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l start -d 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l end -d 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l solver -d 'Solver for the route' -r -f -a "bfs\t''
dfs\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
dead-end-filling\t''
wall-follower\t''
bidirectional-bfs\t''
weighted-a-star\t''
bidirectional-a-star\t''
tremaux\t''
flood-fill\t''
ida-star\t''
left-wall-follower\t''
random-mouse\t''
pledge\t''
chain\t''
cul-de-sac-filling\t''
blind-alley-filling\t''
flood-all-shortest\t''
fringe-search\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s m -l maze -d 'Maze file path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s o -l output -d '.svg, .png or .gif file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -l frames -d 'Most frames of a GIF' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s Z -l zoom -d 'Drawing size' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -l start -d 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -l end -d 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -l solver -d 'Solver for the route' -r -f -a "bfs\t''
dfs\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
dead-end-filling\t''
wall-follower\t''
bidirectional-bfs\t''
weighted-a-star\t''
bidirectional-a-star\t''
tremaux\t''
flood-fill\t''
ida-star\t''
left-wall-follower\t''
random-mouse\t''
pledge\t''
chain\t''
cul-de-sac-filling\t''
blind-alley-filling\t''
flood-all-shortest\t''
fringe-search\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand E" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s o -l output -d 'Maze file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l shape -d 'triangle, square, rhombus, hexagon, octagon, octagon-square, brick, cairo or herringbone' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l rows -d 'Rows of the area to cover' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l cols -d 'Columns of the area to cover' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l generator -r -f -a "bfs\t''
dfs\t''
prim\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
beam-search\t''
a-star\t''
random-walk\t''
loop-erased-walk\t''
recursive-division\t''
sidewinder\t''
binary-tree\t''
eller\t''
aldous-broder\t''
wilson\t''
growing-forest\t''
cellular\t''
mazectric\t''
spiral\t''
unicursal\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l seed -d 'Repeat a maze: the same seed and settings give the same result' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l mask -d 'PNG whose dark pixels give the maze its outline' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l source -d 'Zero-based ROW,COL cell to grow from; may be repeated (default: the middle)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l destination -d 'Zero-based ROW,COL target for a-star and beam-search' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l heuristic -d 'Guide for a-star and beam-search' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l jumble -d 'Randomness added to a-star and beam-search' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l weighting -d 'Cost direction for a-star' -r -f -a "forward\t''
backward\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l extra-loops -d 'Open up to this many extra routes' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l braid -d 'Percentage of dead ends to remove, adding loops' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l sparse -d 'Percentage of open cells to take back from the ends of dead ends' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l mix -d 'How often growing-tree and growing-forest extend their newest cell, in percent' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l gif -d 'Also write an animated .gif of the generation' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s Z -l zoom -d 'Drawing size of the GIF' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l frames -d 'Most frames of the GIF' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -s o -l output -d 'Maze file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l shape -d 'triangle, square, rhombus, hexagon, octagon, octagon-square, brick, cairo or herringbone' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l rows -d 'Rows of the area to cover' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l cols -d 'Columns of the area to cover' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l generator -r -f -a "bfs\t''
dfs\t''
prim\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
beam-search\t''
a-star\t''
random-walk\t''
loop-erased-walk\t''
recursive-division\t''
sidewinder\t''
binary-tree\t''
eller\t''
aldous-broder\t''
wilson\t''
growing-forest\t''
cellular\t''
mazectric\t''
spiral\t''
unicursal\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l seed -d 'Repeat a maze: the same seed and settings give the same result' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l mask -d 'PNG whose dark pixels give the maze its outline' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l source -d 'Zero-based ROW,COL cell to grow from; may be repeated (default: the middle)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l destination -d 'Zero-based ROW,COL target for a-star and beam-search' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l heuristic -d 'Guide for a-star and beam-search' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l jumble -d 'Randomness added to a-star and beam-search' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l weighting -d 'Cost direction for a-star' -r -f -a "forward\t''
backward\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l extra-loops -d 'Open up to this many extra routes' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l braid -d 'Percentage of dead ends to remove, adding loops' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l sparse -d 'Percentage of open cells to take back from the ends of dead ends' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l mix -d 'How often growing-tree and growing-forest extend their newest cell, in percent' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l gif -d 'Also write an animated .gif of the generation' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -s Z -l zoom -d 'Drawing size of the GIF' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -l frames -d 'Most frames of the GIF' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand M" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s m -l maze -d 'Maze file to solve' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l start -d 'Zero-based ROW,COL cell to start from' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l end -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l solver -r -f -a "bfs\t''
dfs\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
dead-end-filling\t''
wall-follower\t''
bidirectional-bfs\t''
weighted-a-star\t''
bidirectional-a-star\t''
tremaux\t''
flood-fill\t''
ida-star\t''
left-wall-follower\t''
random-mouse\t''
pledge\t''
chain\t''
cul-de-sac-filling\t''
blind-alley-filling\t''
flood-all-shortest\t''
fringe-search\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l heuristic -d 'Guide for greedy-best-first, beam-search, ida-star and the a-star variants' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l weight -d 'How strongly weighted-a-star follows its guide, from 1 to 10' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s o -l output -d 'SVG file to write with the route drawn' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l heatmap -d 'Colour the SVG by visit order or by distance from --start' -r -f -a "order\t'The order in which the solver reached cells'
distance\t'Steps from the source, whatever the solver'"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s Z -l zoom -d 'Drawing size of the SVG' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s m -l maze -d 'Maze file to solve' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l start -d 'Zero-based ROW,COL cell to start from' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l end -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l solver -r -f -a "bfs\t''
dfs\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
dead-end-filling\t''
wall-follower\t''
bidirectional-bfs\t''
weighted-a-star\t''
bidirectional-a-star\t''
tremaux\t''
flood-fill\t''
ida-star\t''
left-wall-follower\t''
random-mouse\t''
pledge\t''
chain\t''
cul-de-sac-filling\t''
blind-alley-filling\t''
flood-all-shortest\t''
fringe-search\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l heuristic -d 'Guide for greedy-best-first, beam-search, ida-star and the a-star variants' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l weight -d 'How strongly weighted-a-star follows its guide, from 1 to 10' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s o -l output -d 'SVG file to write with the route drawn' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l heatmap -d 'Colour the SVG by visit order or by distance from --start' -r -f -a "order\t'The order in which the solver reached cells'
distance\t'Steps from the source, whatever the solver'"
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s Z -l zoom -d 'Drawing size of the SVG' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l shape -d 'Cell shape of the mazes' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l rows -d 'Rows of the area each maze covers' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l cols -d 'Columns of the area each maze covers' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l generator -d 'Generators to compare, separated by commas (default: all that suit the shape)' -r -f -a "bfs\t''
dfs\t''
prim\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
beam-search\t''
a-star\t''
random-walk\t''
loop-erased-walk\t''
recursive-division\t''
sidewinder\t''
binary-tree\t''
eller\t''
aldous-broder\t''
wilson\t''
growing-forest\t''
cellular\t''
mazectric\t''
spiral\t''
unicursal\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l solver -d 'Solvers to run on every maze, separated by commas' -r -f -a "bfs\t''
dfs\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
dead-end-filling\t''
wall-follower\t''
bidirectional-bfs\t''
weighted-a-star\t''
bidirectional-a-star\t''
tremaux\t''
flood-fill\t''
ida-star\t''
left-wall-follower\t''
random-mouse\t''
pledge\t''
chain\t''
cul-de-sac-filling\t''
blind-alley-filling\t''
flood-all-shortest\t''
fringe-search\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l seeds -d 'How many seeds to average over' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l first-seed -d 'The first seed; the rest follow it' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l heuristic -d 'Guide for the generators and solvers that use one' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -l csv -d 'Print comma-separated values'
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand compare" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l shape -d 'Cell shape of the mazes' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l rows -d 'Rows of the area each maze covers' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l cols -d 'Columns of the area each maze covers' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l generator -d 'Generators to compare, separated by commas (default: all that suit the shape)' -r -f -a "bfs\t''
dfs\t''
prim\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
beam-search\t''
a-star\t''
random-walk\t''
loop-erased-walk\t''
recursive-division\t''
sidewinder\t''
binary-tree\t''
eller\t''
aldous-broder\t''
wilson\t''
growing-forest\t''
cellular\t''
mazectric\t''
spiral\t''
unicursal\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l solver -d 'Solvers to run on every maze, separated by commas' -r -f -a "bfs\t''
dfs\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
dead-end-filling\t''
wall-follower\t''
bidirectional-bfs\t''
weighted-a-star\t''
bidirectional-a-star\t''
tremaux\t''
flood-fill\t''
ida-star\t''
left-wall-follower\t''
random-mouse\t''
pledge\t''
chain\t''
cul-de-sac-filling\t''
blind-alley-filling\t''
flood-all-shortest\t''
fringe-search\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l seeds -d 'How many seeds to average over' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l first-seed -d 'The first seed; the rest follow it' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l heuristic -d 'Guide for the generators and solvers that use one' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l csv -d 'Print comma-separated values'
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export generate solve compare help" -f -a "gui" -d 'Open the window (the default)'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export generate solve compare help" -f -a "export" -d 'Export a Maze as SVG, PNG or GIF, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export generate solve compare help" -f -a "generate" -d 'Generate a maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export generate solve compare help" -f -a "solve" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export generate solve compare help" -f -a "compare" -d 'Compare generators or solvers over many seeded mazes'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from gui export generate solve compare help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
