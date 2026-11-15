# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_amazeing_global_optspecs
	string join \n config= Z/zoom= C/colors= P/show-perimeter h/help V/version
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

complete -c amazeing -n "__fish_amazeing_needs_command" -l config -d 'TOML file containing command options' -r -F
complete -c amazeing -n "__fish_amazeing_needs_command" -s Z -l zoom -d 'Display size (zoom)' -r
complete -c amazeing -n "__fish_amazeing_needs_command" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_needs_command" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_needs_command" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_needs_command" -s V -l version -d 'Print version'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "create" -d 'Create a Maze'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "C" -d 'Create a Maze'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "view" -d 'View a Maze'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "V" -d 'View a Maze'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "solve" -d 'Solve a Maze'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "S" -d 'Solve a Maze'
complete -c amazeing -n "__fish_amazeing_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s u -l unit-shape -d 'Unit shape' -r -f -a "triangle\t''
square\t''
rhombus\t''
hexagon\t''
octagon\t''
octagon-square\t''
brick\t''
cairo\t''
herringbone\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s m -l maze -d 'File path to dump Maze data' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s r -l rows -d 'Number of rows' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s c -l cols -d 'Number of columns' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s p -l procedure -d 'Maze Generation Procedure' -r -f -a "bfs\t''
dfs\t''
prim\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
dead-end-filling\t''
wall-follower\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s H -l heuristic-function -d 'Heuristic function (to use with AStar)' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s j -l jumble-factor -d 'Weight randomization factor (to use with AStar)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -l max-extra-cycles -d 'Maximum number of independent cycles to add after generation (0 disables)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s w -l weight-direction -d 'Weight direction (ordering) (to use with AStar)' -r -f -a "forward\t''
backward\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s F -l fps -d 'Frame rate per second (controls simulation speed); only valid with --verbose' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s E -l effect -d 'Visual effect to apply during simulation; only valid with --verbose' -r -f -a "torch\t'Torch-light effect: the visiting frontier illuminates nearby cells, with brightness falling off as distance grows'
fish-eye\t'Fish-eye zoom effect: the visiting frontier is magnified; the zoom falls off smoothly as grid-cell distance grows'
glow\t'Glow effect: the visiting-peak color bleeds / glows onto nearby cells, with the tint intensity falling off smoothly with distance'
shockwave-pulse\t'Shockwave-pulse effect: an animated radial ripple emanates from the visiting frontier, displacing vertices in a sine-wave pattern that decays exponentially with distance'
gravity-well\t'Gravity-well effect: vertices near the visiting frontier are pulled inward toward the peak, creating a sinkhole / black-hole warp'
chromatic-wave\t'Chromatic-wave effect: animated luminance rings radiate outward from the visiting frontier as a sine-wave brightness modulation that decays exponentially with distance — no vertex displacement'"
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -l config -d 'TOML file containing command options' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s Z -l zoom -d 'Display size (zoom)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s v -l verbose -d 'Show a simulation of the generation process'
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand create" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s u -l unit-shape -d 'Unit shape' -r -f -a "triangle\t''
square\t''
rhombus\t''
hexagon\t''
octagon\t''
octagon-square\t''
brick\t''
cairo\t''
herringbone\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s m -l maze -d 'File path to dump Maze data' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s r -l rows -d 'Number of rows' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s c -l cols -d 'Number of columns' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s p -l procedure -d 'Maze Generation Procedure' -r -f -a "bfs\t''
dfs\t''
prim\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
dead-end-filling\t''
wall-follower\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s H -l heuristic-function -d 'Heuristic function (to use with AStar)' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s j -l jumble-factor -d 'Weight randomization factor (to use with AStar)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l max-extra-cycles -d 'Maximum number of independent cycles to add after generation (0 disables)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s w -l weight-direction -d 'Weight direction (ordering) (to use with AStar)' -r -f -a "forward\t''
backward\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s F -l fps -d 'Frame rate per second (controls simulation speed); only valid with --verbose' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s E -l effect -d 'Visual effect to apply during simulation; only valid with --verbose' -r -f -a "torch\t'Torch-light effect: the visiting frontier illuminates nearby cells, with brightness falling off as distance grows'
fish-eye\t'Fish-eye zoom effect: the visiting frontier is magnified; the zoom falls off smoothly as grid-cell distance grows'
glow\t'Glow effect: the visiting-peak color bleeds / glows onto nearby cells, with the tint intensity falling off smoothly with distance'
shockwave-pulse\t'Shockwave-pulse effect: an animated radial ripple emanates from the visiting frontier, displacing vertices in a sine-wave pattern that decays exponentially with distance'
gravity-well\t'Gravity-well effect: vertices near the visiting frontier are pulled inward toward the peak, creating a sinkhole / black-hole warp'
chromatic-wave\t'Chromatic-wave effect: animated luminance rings radiate outward from the visiting frontier as a sine-wave brightness modulation that decays exponentially with distance — no vertex displacement'"
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -l config -d 'TOML file containing command options' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s Z -l zoom -d 'Display size (zoom)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s v -l verbose -d 'Show a simulation of the generation process'
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand C" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand view" -s m -l maze -d 'Maze file path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand view" -l config -d 'TOML file containing command options' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand view" -s Z -l zoom -d 'Display size (zoom)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand view" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand view" -s u -l update -d 'View and update'
complete -c amazeing -n "__fish_amazeing_using_subcommand view" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand view" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand V" -s m -l maze -d 'Maze file path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand V" -l config -d 'TOML file containing command options' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand V" -s Z -l zoom -d 'Display size (zoom)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand V" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand V" -s u -l update -d 'View and update'
complete -c amazeing -n "__fish_amazeing_using_subcommand V" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand V" -s h -l help -d 'Print help'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s m -l maze -d 'Maze file path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l start -d 'Initial source cell as zero-based ROW,COL' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l end -d 'Initial destination cell as zero-based ROW,COL' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s p -l procedure -d 'Maze Solving Procedure' -r -f -a "bfs\t''
dfs\t''
prim\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
dead-end-filling\t''
wall-follower\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s H -l heuristic-function -d 'Heuristic function (to use with AStar)' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l max-paths -d 'Maximum number of paths to enumerate with --all-paths' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s F -l fps -d 'Frame rate per second (controls simulation speed); only valid with --verbose' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s E -l effect -d 'Visual effect to apply during simulation; only valid with --verbose' -r -f -a "torch\t'Torch-light effect: the visiting frontier illuminates nearby cells, with brightness falling off as distance grows'
fish-eye\t'Fish-eye zoom effect: the visiting frontier is magnified; the zoom falls off smoothly as grid-cell distance grows'
glow\t'Glow effect: the visiting-peak color bleeds / glows onto nearby cells, with the tint intensity falling off smoothly with distance'
shockwave-pulse\t'Shockwave-pulse effect: an animated radial ripple emanates from the visiting frontier, displacing vertices in a sine-wave pattern that decays exponentially with distance'
gravity-well\t'Gravity-well effect: vertices near the visiting frontier are pulled inward toward the peak, creating a sinkhole / black-hole warp'
chromatic-wave\t'Chromatic-wave effect: animated luminance rings radiate outward from the visiting frontier as a sine-wave brightness modulation that decays exponentially with distance — no vertex displacement'"
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l config -d 'TOML file containing command options' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s Z -l zoom -d 'Display size (zoom)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -l all-paths -d 'Find and show every simple path (alternative routes) from source to destination'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s v -l verbose -d 'Show a simulation of the solving process'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand solve" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s m -l maze -d 'Maze file path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l start -d 'Initial source cell as zero-based ROW,COL' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l end -d 'Initial destination cell as zero-based ROW,COL' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s p -l procedure -d 'Maze Solving Procedure' -r -f -a "bfs\t''
dfs\t''
prim\t''
greedy-best-first\t''
beam-search\t''
a-star\t''
kruskal\t''
growing-tree\t''
hunt-and-kill\t''
dead-end-filling\t''
wall-follower\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s H -l heuristic-function -d 'Heuristic function (to use with AStar)' -r -f -a "manhattan\t''
euclidean\t''
chebyshev\t''
octile\t''
hex\t'Hexagonal (odd-r offset) distance. Exact for hexagon grids'
dijkstra\t''"
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l max-paths -d 'Maximum number of paths to enumerate with --all-paths' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s F -l fps -d 'Frame rate per second (controls simulation speed); only valid with --verbose' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s E -l effect -d 'Visual effect to apply during simulation; only valid with --verbose' -r -f -a "torch\t'Torch-light effect: the visiting frontier illuminates nearby cells, with brightness falling off as distance grows'
fish-eye\t'Fish-eye zoom effect: the visiting frontier is magnified; the zoom falls off smoothly as grid-cell distance grows'
glow\t'Glow effect: the visiting-peak color bleeds / glows onto nearby cells, with the tint intensity falling off smoothly with distance'
shockwave-pulse\t'Shockwave-pulse effect: an animated radial ripple emanates from the visiting frontier, displacing vertices in a sine-wave pattern that decays exponentially with distance'
gravity-well\t'Gravity-well effect: vertices near the visiting frontier are pulled inward toward the peak, creating a sinkhole / black-hole warp'
chromatic-wave\t'Chromatic-wave effect: animated luminance rings radiate outward from the visiting frontier as a sine-wave brightness modulation that decays exponentially with distance — no vertex displacement'"
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l config -d 'TOML file containing command options' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s Z -l zoom -d 'Display size (zoom)' -r
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s C -l colors -d 'Color file (.toml) path' -r -F
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -l all-paths -d 'Find and show every simple path (alternative routes) from source to destination'
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s v -l verbose -d 'Show a simulation of the solving process'
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s P -l show-perimeter -d 'Draw maze bound (perimeter)'
complete -c amazeing -n "__fish_amazeing_using_subcommand S" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from create view solve help" -f -a "create" -d 'Create a Maze'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from create view solve help" -f -a "view" -d 'View a Maze'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from create view solve help" -f -a "solve" -d 'Solve a Maze'
complete -c amazeing -n "__fish_amazeing_using_subcommand help; and not __fish_seen_subcommand_from create view solve help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
