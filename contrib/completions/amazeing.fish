# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_amazeing_global_optspecs
    string join \n C/colors= q/quiet h/help V/version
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
complete -c amazeing -n "__fish_amazeing_needs_command" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_needs_command" -s V -l version -d 'Print version'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "build" -d 'Open the window on Build'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "solve" -d 'Open the window on Solve'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "generate" -d 'Write a new maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "report" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "export" -d 'Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "list" -d 'List the shapes, generators, solvers or themes, with what each is'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "theme-preview" -d 'Draw a theme preview as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "shape-preview" -d 'Draw a shape preview as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "maze-preview" -d 'Draw a maze preview as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_needs_command" -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l shape -d 'A cell shape, such as square, hexagon or deltoidal' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l wrap -d 'Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle' -r -f -a "none\t'A flat grid'
horizontal\t'The left and right edges join: a cylinder'
both\t'Left to right and top to bottom: a torus'"
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l weave -d 'Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l floors -d 'Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l outline -d 'Cut the grid to a built-in shape (flat grids of one floor)' -r -f -a "heart\t''
star\t''
circle\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l text -d 'Cut the grid to these letters, at most 24 (flat grids of one floor)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l symmetry -d 'Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids of one floor; not every shape can)' -r -f -a "none\t'They need not'
mirrored\t'The right half is the left one in a mirror'
half-turn\t'Turned half way round, the maze is the same'"
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l stairs -d 'Stairs between each floor and the next' -r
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
roman\t''
origin-shift\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l seed -d 'Repeat a maze: the same seed and settings give the same result' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l start -d 'Zero-based ROW,COL cell to start from; with --goal, the maze is made at once (needs --rows and --cols)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l goal -d 'Zero-based ROW,COL cell to reach' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l routes -d 'Routes between start and goal besides the first, at most this many' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -l watch -d 'Watch the maze being made'
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand build" -s h -l help -d 'Print help (see more with \'--help\')'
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
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s o -l output -d 'Maze file to write' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l shape -d 'A cell shape, such as square, hexagon or deltoidal' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l wrap -d 'Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle' -r -f -a "none\t'A flat grid'
horizontal\t'The left and right edges join: a cylinder'
both\t'Left to right and top to bottom: a torus'"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l weave -d 'Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l floors -d 'Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l outline -d 'Cut the grid to a built-in shape (flat grids of one floor)' -r -f -a "heart\t''
star\t''
circle\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l text -d 'Cut the grid to these letters, at most 24 (flat grids of one floor)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l symmetry -d 'Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids of one floor; not every shape can)' -r -f -a "none\t'They need not'
mirrored\t'The right half is the left one in a mirror'
half-turn\t'Turned half way round, the maze is the same'"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l stairs -d 'Stairs between each floor and the next' -r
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
roman\t''
origin-shift\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l seed -d 'Repeat a maze: the same seed and settings give the same result' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l difficulty -d 'Try up to 32 seeds, from --seed on, for a maze of this difficulty, walked from the middle to the farthest cell' -r -f -a "easy\t''
medium\t''
hard\t''
expert\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l count -d 'Mazes to make, from --seed on, one seed each; more than one needs a .pdf --output' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l paper -d 'Paper size of a .pdf output' -r -f -a "a4\t'210 × 297 mm'
letter\t'8.5 × 11 inches'"
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l per-page -d 'Mazes across and down each page of a .pdf output, as COLSxROWS (1 to 6 each)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -l solution -d 'Add pages with each maze\'s route from start to goal after the mazes of a .pdf output'
complete -c amazeing -n "__fish_amazeing_using_subcommand generate" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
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
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -l json -d 'Print JSON: one object with every figure'
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand report" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s o -l output -d '.svg, .png, .gif or .pdf file to write, or .txt for a micromouse map' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l wall-width -d 'How thick thin walls are, in pixels: 0.5 to 10' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l effects -d 'Effects to draw into a GIF, comma-separated: torch, ripple (as colour), trail, reveal, flow, frontier, backtrack, beacon, calm; pop moves cells and is left out' -r -f -a "torch\t'Cells fade toward the background away from the newest cell'
ripple\t'Rings of light and shade travel out from each newly reached cell, pushing cells gently aside where cells may move'
trail\t'Along the run: newly reached cells keep a fading glow in the accent'
cell-transitions\t'Fade between cell colours during watched runs. Not drawn in standalone GIFs'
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
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l paper -d 'Paper size of a .pdf output' -r -f -a "a4\t'210 × 297 mm'
letter\t'8.5 × 11 inches'"
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l per-page -d 'Mazes across and down each page of a .pdf output, as COLSxROWS (1 to 6 each)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l thin-walls -d 'Draw passages as cells and walls as lines between them'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l walls-only -d 'Draw only walls, using the passage cell colors'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l no-seam-marks -d 'Leave out the bars that mark passages across a wrapped grid\'s joined edges'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -l solution -d 'Add pages with each maze\'s route from start to goal after the mazes of a .pdf output'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand export" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand list" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand list" -l json -d 'Print JSON: an array of objects'
complete -c amazeing -n "__fish_amazeing_using_subcommand list" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand list" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand theme-preview" -s o -l output -d 'With FILE, the SVG to write; without it, the folder [default: docs/assets/themes]' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand theme-preview" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand theme-preview" -l here -d 'Write into the current folder instead'
complete -c amazeing -n "__fish_amazeing_using_subcommand theme-preview" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand theme-preview" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand shape-preview" -s o -l output -d 'With SHAPE, the SVG to write; without it, the folder [default: docs/assets/shapes]' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand shape-preview" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand shape-preview" -l here -d 'Write into the current folder instead'
complete -c amazeing -n "__fish_amazeing_using_subcommand shape-preview" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand shape-preview" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand maze-preview" -s o -l output -d 'With MAZE, the SVG to write; without it, the folder [default: docs/assets/mazes]' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand maze-preview" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand maze-preview" -l here -d 'Write into the current folder instead'
complete -c amazeing -n "__fish_amazeing_using_subcommand maze-preview" -s q -l quiet -d 'Print no notes, and no seed after `generate`; errors still show'
complete -c amazeing -n "__fish_amazeing_using_subcommand maze-preview" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "build" -d 'Open the window on Build'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "solve" -d 'Open the window on Solve'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "generate" -d 'Write a new maze file, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "report" -d 'Solve a maze file and print statistics, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "export" -d 'Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "list" -d 'List the shapes, generators, solvers or themes, with what each is'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "theme-preview" -d 'Draw a theme preview as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "shape-preview" -d 'Draw a shape preview as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "maze-preview" -d 'Draw a maze preview as SVG, without opening a window'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from build solve generate report export list theme-preview shape-preview maze-preview help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
