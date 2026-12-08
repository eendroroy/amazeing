# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_amazeing_global_optspecs
    string join \n C/colors= h/help V/version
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
complete -c amazeing -n "__fish_amazeing_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_needs_command" -s V -l version -d 'Print version'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "build" -d 'Open the window on Build'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "solve" -d 'Open the window on Solve'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "play" -d 'Open the window on Play'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "generate" -d 'Write a new maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "report" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "export" -d 'Draw a maze as SVG, PNG or GIF, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l shape -d 'A cell shape, such as square, hexagon or deltoidal' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l rows -d 'Rows of the area to cover' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l cols -d 'Columns of the area to cover' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l generator -r -f -a "bfs\t''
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
unicursal\t''
houston\t''
gradient\t''
edge-kruskal\t''
fractal\t''
bsp\t''
ant\t''
drunkards-walk\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l seed -d 'Repeat a maze: the same seed and settings give the same result' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l start -d 'Zero-based ROW,COL cell to start from; with --goal, the maze is made at once (needs --rows and --cols)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l goal -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l routes -d 'Routes between start and goal besides the first, at most this many' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l watch -d 'Watch the maze being made'
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l start -d 'Zero-based ROW,COL cell to start from' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l goal -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l solver -d 'Solvers, separated by commas: the first is the chosen one, up to eight more are compared' -r -f -a "bfs\t''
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
fringe-search\t''
dijkstra\t''
lee\t''
iterative-deepening\t''
jump-search\t''
swarm\t''
ant-colony\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l heuristic -d 'Heuristics, separated by commas, one for each solver in the order of --solver (a solver that uses none ignores its own); the last one given repeats [default: auto]' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''
geometric\t'Straight line between cell centres. Safe on every shape'
auto\t'The strongest safe estimate for the shape'
landmarks\t'The cheapest costs from a few far-apart cells, walls and terrain included. Safe on every maze'"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l watch -d 'Watch the run'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l stats -d 'Open the statistics window'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -l code -d 'Open a shared challenge; it brings its own start and goal' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -l start -d 'Zero-based ROW,COL cell to start from' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -l goal -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -l keys -d 'Keys to collect before the goal counts' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -l chaser -d 'Solver of an enemy that follows the walker' -r -f -a "bfs\t''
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
fringe-search\t''
dijkstra\t''
lee\t''
iterative-deepening\t''
jump-search\t''
swarm\t''
ant-colony\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -l rival -d 'Solver that walks against the player' -r -f -a "bfs\t''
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
fringe-search\t''
dijkstra\t''
lee\t''
iterative-deepening\t''
jump-search\t''
swarm\t''
ant-colony\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -l fog -d 'Show only the cells within this many steps of the walker' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand play" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s o -l output -d 'Maze file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l shape -d 'A cell shape, such as square, hexagon or deltoidal' -r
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
unicursal\t''
houston\t''
gradient\t''
edge-kruskal\t''
fractal\t''
bsp\t''
ant\t''
drunkards-walk\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l seed -d 'Repeat a maze: the same seed and settings give the same result' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -l start -r
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -l goal -r
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -l solver -r -f -a "bfs\t''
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
fringe-search\t''
dijkstra\t''
lee\t''
iterative-deepening\t''
jump-search\t''
swarm\t''
ant-colony\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -l heuristic -d 'Heuristic for a solver that uses one' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''
geometric\t'Straight line between cell centres. Safe on every shape'
auto\t'The strongest safe estimate for the shape'
landmarks\t'The cheapest costs from a few far-apart cells, walls and terrain included. Safe on every maze'"
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s o -l output -d '.svg, .png or .gif file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l wall-width -d 'How thick thin walls are, in pixels: 0.5 to 10' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l start -d 'Zero-based ROW,COL cell to start from' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l goal -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l thin-walls -d 'Draw passages as cells and walls as lines between them'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve play generate report export help" -f -a "build" -d 'Open the window on Build'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve play generate report export help" -f -a "solve" -d 'Open the window on Solve'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve play generate report export help" -f -a "play" -d 'Open the window on Play'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve play generate report export help" -f -a "generate" -d 'Write a new maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve play generate report export help" -f -a "report" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve play generate report export help" -f -a "export" -d 'Draw a maze as SVG, PNG or GIF, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve play generate report export help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
