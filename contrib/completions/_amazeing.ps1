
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
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'TOML file containing command options')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a Maze')
            [CompletionResult]::new('C', 'C', [CompletionResultType]::ParameterValue, 'Create a Maze')
            [CompletionResult]::new('view', 'view', [CompletionResultType]::ParameterValue, 'View a Maze')
            [CompletionResult]::new('V', 'V', [CompletionResultType]::ParameterValue, 'View a Maze')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Solve a Maze')
            [CompletionResult]::new('S', 'S', [CompletionResultType]::ParameterValue, 'Solve a Maze')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;create' {
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'Unit shape')
            [CompletionResult]::new('--unit-shape', '--unit-shape', [CompletionResultType]::ParameterName, 'Unit shape')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'File path to dump Maze data')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'File path to dump Maze data')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Number of rows')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Number of rows')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Number of columns')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Number of columns')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Maze Generation Procedure')
            [CompletionResult]::new('--procedure', '--procedure', [CompletionResultType]::ParameterName, 'Maze Generation Procedure')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('--heuristic-function', '--heuristic-function', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('-j', '-j', [CompletionResultType]::ParameterName, 'Weight randomization factor (to use with AStar)')
            [CompletionResult]::new('--jumble-factor', '--jumble-factor', [CompletionResultType]::ParameterName, 'Weight randomization factor (to use with AStar)')
            [CompletionResult]::new('--max-extra-cycles', '--max-extra-cycles', [CompletionResultType]::ParameterName, 'Maximum number of independent cycles to add after generation (0 disables)')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Weight direction (ordering) (to use with AStar)')
            [CompletionResult]::new('--weight-direction', '--weight-direction', [CompletionResultType]::ParameterName, 'Weight direction (ordering) (to use with AStar)')
            [CompletionResult]::new('-F', '-F ', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('--fps', '--fps', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--effect', '--effect', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'TOML file containing command options')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show a simulation of the generation process')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show a simulation of the generation process')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;C' {
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'Unit shape')
            [CompletionResult]::new('--unit-shape', '--unit-shape', [CompletionResultType]::ParameterName, 'Unit shape')
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'File path to dump Maze data')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'File path to dump Maze data')
            [CompletionResult]::new('-r', '-r', [CompletionResultType]::ParameterName, 'Number of rows')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Number of rows')
            [CompletionResult]::new('-c', '-c', [CompletionResultType]::ParameterName, 'Number of columns')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Number of columns')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Maze Generation Procedure')
            [CompletionResult]::new('--procedure', '--procedure', [CompletionResultType]::ParameterName, 'Maze Generation Procedure')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('--heuristic-function', '--heuristic-function', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('-j', '-j', [CompletionResultType]::ParameterName, 'Weight randomization factor (to use with AStar)')
            [CompletionResult]::new('--jumble-factor', '--jumble-factor', [CompletionResultType]::ParameterName, 'Weight randomization factor (to use with AStar)')
            [CompletionResult]::new('--max-extra-cycles', '--max-extra-cycles', [CompletionResultType]::ParameterName, 'Maximum number of independent cycles to add after generation (0 disables)')
            [CompletionResult]::new('-w', '-w', [CompletionResultType]::ParameterName, 'Weight direction (ordering) (to use with AStar)')
            [CompletionResult]::new('--weight-direction', '--weight-direction', [CompletionResultType]::ParameterName, 'Weight direction (ordering) (to use with AStar)')
            [CompletionResult]::new('-F', '-F ', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('--fps', '--fps', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--effect', '--effect', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'TOML file containing command options')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show a simulation of the generation process')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show a simulation of the generation process')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;view' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'TOML file containing command options')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'View and update')
            [CompletionResult]::new('--update', '--update', [CompletionResultType]::ParameterName, 'View and update')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;V' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'TOML file containing command options')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-u', '-u', [CompletionResultType]::ParameterName, 'View and update')
            [CompletionResult]::new('--update', '--update', [CompletionResultType]::ParameterName, 'View and update')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;solve' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Initial source cell as zero-based ROW,COL')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Initial destination cell as zero-based ROW,COL')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Maze Solving Procedure')
            [CompletionResult]::new('--procedure', '--procedure', [CompletionResultType]::ParameterName, 'Maze Solving Procedure')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('--heuristic-function', '--heuristic-function', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('--max-paths', '--max-paths', [CompletionResultType]::ParameterName, 'Maximum number of paths to enumerate with --all-paths')
            [CompletionResult]::new('-F', '-F ', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('--fps', '--fps', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--effect', '--effect', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'TOML file containing command options')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--all-paths', '--all-paths', [CompletionResultType]::ParameterName, 'Find and show every simple path (alternative routes) from source to destination')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show a simulation of the solving process')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show a simulation of the solving process')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;S' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Initial source cell as zero-based ROW,COL')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Initial destination cell as zero-based ROW,COL')
            [CompletionResult]::new('-p', '-p', [CompletionResultType]::ParameterName, 'Maze Solving Procedure')
            [CompletionResult]::new('--procedure', '--procedure', [CompletionResultType]::ParameterName, 'Maze Solving Procedure')
            [CompletionResult]::new('-H', '-H ', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('--heuristic-function', '--heuristic-function', [CompletionResultType]::ParameterName, 'Heuristic function (to use with AStar)')
            [CompletionResult]::new('--max-paths', '--max-paths', [CompletionResultType]::ParameterName, 'Maximum number of paths to enumerate with --all-paths')
            [CompletionResult]::new('-F', '-F ', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('--fps', '--fps', [CompletionResultType]::ParameterName, 'Frame rate per second (controls simulation speed); only valid with --verbose')
            [CompletionResult]::new('-E', '-E ', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--effect', '--effect', [CompletionResultType]::ParameterName, 'Visual effect to apply during simulation; only valid with --verbose')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'TOML file containing command options')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Display size (zoom)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--all-paths', '--all-paths', [CompletionResultType]::ParameterName, 'Find and show every simple path (alternative routes) from source to destination')
            [CompletionResult]::new('-v', '-v', [CompletionResultType]::ParameterName, 'Show a simulation of the solving process')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show a simulation of the solving process')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;help' {
            [CompletionResult]::new('create', 'create', [CompletionResultType]::ParameterValue, 'Create a Maze')
            [CompletionResult]::new('view', 'view', [CompletionResultType]::ParameterValue, 'View a Maze')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Solve a Maze')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;help;create' {
            break
        }
        'amazeing;help;view' {
            break
        }
        'amazeing;help;solve' {
            break
        }
        'amazeing;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
