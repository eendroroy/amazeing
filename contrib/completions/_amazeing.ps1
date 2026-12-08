
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'amazeing' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'amazeing'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'amazeing' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('build', 'build', [CompletionResultType]::ParameterValue, 'Open the window on Build')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Open the window on Solve')
            [CompletionResult]::new('play', 'play', [CompletionResultType]::ParameterValue, 'Open the window on Play')
            [CompletionResult]::new('generate', 'generate', [CompletionResultType]::ParameterValue, 'Write a new maze file, without opening a window')
            [CompletionResult]::new('report', 'report', [CompletionResultType]::ParameterValue, 'Solve a maze file and print statistics, without opening a window')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Draw a maze as SVG, PNG or GIF, without opening a window')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;build' {
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'A cell shape, such as square, hexagon or deltoidal')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Rows of the area to cover')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Columns of the area to cover')
            [CompletionResult]::new('--generator', '--generator', [CompletionResultType]::ParameterName, 'generator')
            [CompletionResult]::new('--seed', '--seed', [CompletionResultType]::ParameterName, 'Repeat a maze: the same seed and settings give the same result')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to start from; with --goal, the maze is made at once (needs --rows and --cols)')
            [CompletionResult]::new('--goal', '--goal', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to reach')
            [CompletionResult]::new('--routes', '--routes', [CompletionResultType]::ParameterName, 'Routes between start and goal besides the first, at most this many')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Watch the maze being made')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;solve' {
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to start from')
            [CompletionResult]::new('--goal', '--goal', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to reach')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'Solvers, separated by commas: the first is the chosen one, up to eight more are compared')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Heuristics, separated by commas, one for each solver in the order of --solver (a solver that uses none ignores its own); the last one given repeats [default: auto]')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--watch', '--watch', [CompletionResultType]::ParameterName, 'Watch the run')
            [CompletionResult]::new('--stats', '--stats', [CompletionResultType]::ParameterName, 'Open the statistics window')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;play' {
            [CompletionResult]::new('--code', '--code', [CompletionResultType]::ParameterName, 'Open a shared challenge; it brings its own start and goal')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to start from')
            [CompletionResult]::new('--goal', '--goal', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to reach')
            [CompletionResult]::new('--keys', '--keys', [CompletionResultType]::ParameterName, 'Keys to collect before the goal counts')
            [CompletionResult]::new('--chaser', '--chaser', [CompletionResultType]::ParameterName, 'Solver of an enemy that follows the walker')
            [CompletionResult]::new('--rival', '--rival', [CompletionResultType]::ParameterName, 'Solver that walks against the player')
            [CompletionResult]::new('--fog', '--fog', [CompletionResultType]::ParameterName, 'Show only the cells within this many steps of the walker')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;generate' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'A cell shape, such as square, hexagon or deltoidal')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Rows of the area to cover')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Columns of the area to cover')
            [CompletionResult]::new('--generator', '--generator', [CompletionResultType]::ParameterName, 'generator')
            [CompletionResult]::new('--seed', '--seed', [CompletionResultType]::ParameterName, 'Repeat a maze: the same seed and settings give the same result')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;report' {
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'start')
            [CompletionResult]::new('--goal', '--goal', [CompletionResultType]::ParameterName, 'goal')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'solver')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Heuristic for a solver that uses one')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;export' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, '.svg, .png or .gif file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, '.svg, .png or .gif file to write')
            [CompletionResult]::new('--wall-width', '--wall-width', [CompletionResultType]::ParameterName, 'How thick thin walls are, in pixels: 0.5 to 10')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to start from')
            [CompletionResult]::new('--goal', '--goal', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to reach')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--thin-walls', '--thin-walls', [CompletionResultType]::ParameterName, 'Draw passages as cells and walls as lines between them')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;help' {
            [CompletionResult]::new('build', 'build', [CompletionResultType]::ParameterValue, 'Open the window on Build')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Open the window on Solve')
            [CompletionResult]::new('play', 'play', [CompletionResultType]::ParameterValue, 'Open the window on Play')
            [CompletionResult]::new('generate', 'generate', [CompletionResultType]::ParameterValue, 'Write a new maze file, without opening a window')
            [CompletionResult]::new('report', 'report', [CompletionResultType]::ParameterValue, 'Solve a maze file and print statistics, without opening a window')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Draw a maze as SVG, PNG or GIF, without opening a window')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;help;build' {
            break
        }
        'amazeing;help;solve' {
            break
        }
        'amazeing;help;play' {
            break
        }
        'amazeing;help;generate' {
            break
        }
        'amazeing;help;report' {
            break
        }
        'amazeing;help;export' {
            break
        }
        'amazeing;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
