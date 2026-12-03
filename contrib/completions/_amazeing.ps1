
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
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('gui', 'gui', [CompletionResultType]::ParameterValue, 'Open the window (the default)')
            [CompletionResult]::new('G', 'G', [CompletionResultType]::ParameterValue, 'Open the window (the default)')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a Maze as SVG, without opening a window')
            [CompletionResult]::new('E', 'E', [CompletionResultType]::ParameterValue, 'Export a Maze as SVG, without opening a window')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;gui' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file to open')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file to open')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;G' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file to open')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file to open')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;export' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'SVG file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'SVG file to write')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;E' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file path')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'SVG file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'SVG file to write')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;help' {
            [CompletionResult]::new('gui', 'gui', [CompletionResultType]::ParameterValue, 'Open the window (the default)')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a Maze as SVG, without opening a window')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;help;gui' {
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
