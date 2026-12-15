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
drunkards-walk\t''
classical\t''
chartres\t''
roman\t''"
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
drunkards-walk\t''
classical\t''
chartres\t''
roman\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l seed -d 'Repeat a maze: the same seed and settings give the same result' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l mask -d 'Cut the grid to the dark parts of a picture (PNG, JPEG or WebP)' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l map -d 'Make the maze from a picture of a map (PNG, JPEG or WebP): its streets, water and parks' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l osm-bbox -d 'Make the maze from OpenStreetMap\'s streets, water and parks in an area, given as south,west,north,east in degrees (at most 0.25° a side); needs the network' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l osm-place -d 'Like --osm-bbox, for the place OpenStreetMap\'s search finds first (its middle, at most 0.25° a side)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l map-kind -d 'What the map becomes' -r -f -a "streets\t'The street network itself, loops and all, ready to solve'
in-streets\t'A perfect maze carved inside the streets'
in-land\t'A maze over the land, everything but the water'"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l road-style -d 'The colours the map draws its roads in' -r -f -a "light\t'Pale yellow and orange roads on a light map'
grey\t'Blue-grey, pale blue and grey roads on a near-white map'
dark\t'Grey roads on a near-black map'
picked\t'Colours picked from the picture'"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l road-color -d 'A road colour as #rrggbb, in place of the style; repeat for more' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l tolerance -d 'How far, in RGB, a pixel may be from a road colour' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l coverage -d 'The share of a cell, in percent, that must be road' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l no-water -d 'Leave water out of the streets'
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l no-parks -d 'Leave parks out of the streets'
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s h -l help -d 'Print help (see more with \'--help\')'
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
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l effects -d 'Effects to draw into a GIF, comma-separated: torch, ripple (as colour), trail, reveal, flow, frontier, backtrack, beacon, calm; pop moves cells and is left out' -r -f -a "torch\t'Cells fade toward the background away from the newest cell'
ripple\t'Rings of light and shade travel out from each newly reached cell, pushing cells gently aside where cells may move'
trail\t'Along the run: newly reached cells keep a fading glow in the accent'
pop\t'Along the run: newly reached cells grow to full size'
reveal\t'Along the run: cells not reached yet sit sunk toward the background'
flow\t'Along the run: a bright band travels along the found route'
frontier\t'Along the run: cells a run is done with that still have an unreached open cell beside them glow softly'
backtrack\t'Along the run: cells the run stepped back past turn a muted grey'
beacon\t'A soft halo in the accent around the start and the goal; still under Calm'
calm\t'Calm: keeps the effects that only change colours and leaves out the ripples, pop and flow, which move'"
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l strength -d 'How far the effects reach and how strong they are: 0.5 to 2.0' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l start -d 'Zero-based ROW,COL cell to start from' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l goal -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l thin-walls -d 'Draw passages as cells and walls as lines between them'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export help" -f -a "build" -d 'Open the window on Build'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export help" -f -a "solve" -d 'Open the window on Solve'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export help" -f -a "generate" -d 'Write a new maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export help" -f -a "report" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export help" -f -a "export" -d 'Draw a maze as SVG, PNG or GIF, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
