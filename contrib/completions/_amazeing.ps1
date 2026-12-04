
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
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a Maze as SVG, PNG or GIF, without opening a window')
            [CompletionResult]::new('E', 'E', [CompletionResultType]::ParameterValue, 'Export a Maze as SVG, PNG or GIF, without opening a window')
            [CompletionResult]::new('generate', 'generate', [CompletionResultType]::ParameterValue, 'Generate a maze file, without opening a window')
            [CompletionResult]::new('M', 'M', [CompletionResultType]::ParameterValue, 'Generate a maze file, without opening a window')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Solve a maze file and print statistics, without opening a window')
            [CompletionResult]::new('S', 'S', [CompletionResultType]::ParameterValue, 'Solve a maze file and print statistics, without opening a window')
            [CompletionResult]::new('compare', 'compare', [CompletionResultType]::ParameterValue, 'Compare generators or solvers over many seeded mazes')
            [CompletionResult]::new('C', 'C', [CompletionResultType]::ParameterValue, 'Compare generators or solvers over many seeded mazes')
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
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, '.svg, .png or .gif file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, '.svg, .png or .gif file to write')
            [CompletionResult]::new('--frames', '--frames', [CompletionResultType]::ParameterName, 'Most frames of a GIF')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'Solver for the route')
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
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, '.svg, .png or .gif file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, '.svg, .png or .gif file to write')
            [CompletionResult]::new('--frames', '--frames', [CompletionResultType]::ParameterName, 'Most frames of a GIF')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Draw the shortest path from this zero-based ROW,COL cell (needs --end)')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Draw the shortest path to this zero-based ROW,COL cell (needs --start)')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'Solver for the route')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;generate' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'triangle, square, rhombus, hexagon, octagon, octagon-square, brick, cairo or herringbone')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Rows of the area to cover')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Columns of the area to cover')
            [CompletionResult]::new('--generator', '--generator', [CompletionResultType]::ParameterName, 'generator')
            [CompletionResult]::new('--seed', '--seed', [CompletionResultType]::ParameterName, 'Repeat a maze: the same seed and settings give the same result')
            [CompletionResult]::new('--mask', '--mask', [CompletionResultType]::ParameterName, 'PNG whose dark pixels give the maze its outline')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to grow from; may be repeated (default: the middle)')
            [CompletionResult]::new('--destination', '--destination', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL target for a-star and beam-search')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Guide for a-star and beam-search')
            [CompletionResult]::new('--jumble', '--jumble', [CompletionResultType]::ParameterName, 'Randomness added to a-star and beam-search')
            [CompletionResult]::new('--weighting', '--weighting', [CompletionResultType]::ParameterName, 'Cost direction for a-star')
            [CompletionResult]::new('--extra-loops', '--extra-loops', [CompletionResultType]::ParameterName, 'Open up to this many extra routes')
            [CompletionResult]::new('--braid', '--braid', [CompletionResultType]::ParameterName, 'Percentage of dead ends to remove, adding loops')
            [CompletionResult]::new('--sparse', '--sparse', [CompletionResultType]::ParameterName, 'Percentage of open cells to take back from the ends of dead ends')
            [CompletionResult]::new('--mix', '--mix', [CompletionResultType]::ParameterName, 'How often growing-tree and growing-forest extend their newest cell, in percent')
            [CompletionResult]::new('--gif', '--gif', [CompletionResultType]::ParameterName, 'Also write an animated .gif of the generation')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size of the GIF')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size of the GIF')
            [CompletionResult]::new('--frames', '--frames', [CompletionResultType]::ParameterName, 'Most frames of the GIF')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;M' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'triangle, square, rhombus, hexagon, octagon, octagon-square, brick, cairo or herringbone')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Rows of the area to cover')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Columns of the area to cover')
            [CompletionResult]::new('--generator', '--generator', [CompletionResultType]::ParameterName, 'generator')
            [CompletionResult]::new('--seed', '--seed', [CompletionResultType]::ParameterName, 'Repeat a maze: the same seed and settings give the same result')
            [CompletionResult]::new('--mask', '--mask', [CompletionResultType]::ParameterName, 'PNG whose dark pixels give the maze its outline')
            [CompletionResult]::new('--source', '--source', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to grow from; may be repeated (default: the middle)')
            [CompletionResult]::new('--destination', '--destination', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL target for a-star and beam-search')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Guide for a-star and beam-search')
            [CompletionResult]::new('--jumble', '--jumble', [CompletionResultType]::ParameterName, 'Randomness added to a-star and beam-search')
            [CompletionResult]::new('--weighting', '--weighting', [CompletionResultType]::ParameterName, 'Cost direction for a-star')
            [CompletionResult]::new('--extra-loops', '--extra-loops', [CompletionResultType]::ParameterName, 'Open up to this many extra routes')
            [CompletionResult]::new('--braid', '--braid', [CompletionResultType]::ParameterName, 'Percentage of dead ends to remove, adding loops')
            [CompletionResult]::new('--sparse', '--sparse', [CompletionResultType]::ParameterName, 'Percentage of open cells to take back from the ends of dead ends')
            [CompletionResult]::new('--mix', '--mix', [CompletionResultType]::ParameterName, 'How often growing-tree and growing-forest extend their newest cell, in percent')
            [CompletionResult]::new('--gif', '--gif', [CompletionResultType]::ParameterName, 'Also write an animated .gif of the generation')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size of the GIF')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size of the GIF')
            [CompletionResult]::new('--frames', '--frames', [CompletionResultType]::ParameterName, 'Most frames of the GIF')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;solve' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file to solve')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file to solve')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to start from')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to reach')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'solver')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Guide for greedy-best-first, beam-search, ida-star and the a-star variants')
            [CompletionResult]::new('--weight', '--weight', [CompletionResultType]::ParameterName, 'How strongly weighted-a-star follows its guide, from 1 to 10')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'SVG file to write with the route drawn')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'SVG file to write with the route drawn')
            [CompletionResult]::new('--heatmap', '--heatmap', [CompletionResultType]::ParameterName, 'Colour the SVG by visit order or by distance from --start')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size of the SVG')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size of the SVG')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;S' {
            [CompletionResult]::new('-m', '-m', [CompletionResultType]::ParameterName, 'Maze file to solve')
            [CompletionResult]::new('--maze', '--maze', [CompletionResultType]::ParameterName, 'Maze file to solve')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to start from')
            [CompletionResult]::new('--end', '--end', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to reach')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'solver')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Guide for greedy-best-first, beam-search, ida-star and the a-star variants')
            [CompletionResult]::new('--weight', '--weight', [CompletionResultType]::ParameterName, 'How strongly weighted-a-star follows its guide, from 1 to 10')
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'SVG file to write with the route drawn')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'SVG file to write with the route drawn')
            [CompletionResult]::new('--heatmap', '--heatmap', [CompletionResultType]::ParameterName, 'Colour the SVG by visit order or by distance from --start')
            [CompletionResult]::new('-Z', '-Z ', [CompletionResultType]::ParameterName, 'Drawing size of the SVG')
            [CompletionResult]::new('--zoom', '--zoom', [CompletionResultType]::ParameterName, 'Drawing size of the SVG')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;compare' {
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'Cell shape of the mazes')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Rows of the area each maze covers')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Columns of the area each maze covers')
            [CompletionResult]::new('--generator', '--generator', [CompletionResultType]::ParameterName, 'Generators to compare, separated by commas (default: all that suit the shape)')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'Solvers to run on every maze, separated by commas')
            [CompletionResult]::new('--seeds', '--seeds', [CompletionResultType]::ParameterName, 'How many seeds to average over')
            [CompletionResult]::new('--first-seed', '--first-seed', [CompletionResultType]::ParameterName, 'The first seed; the rest follow it')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Guide for the generators and solvers that use one')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--csv', '--csv', [CompletionResultType]::ParameterName, 'Print comma-separated values')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;C' {
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'Cell shape of the mazes')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Rows of the area each maze covers')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Columns of the area each maze covers')
            [CompletionResult]::new('--generator', '--generator', [CompletionResultType]::ParameterName, 'Generators to compare, separated by commas (default: all that suit the shape)')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'Solvers to run on every maze, separated by commas')
            [CompletionResult]::new('--seeds', '--seeds', [CompletionResultType]::ParameterName, 'How many seeds to average over')
            [CompletionResult]::new('--first-seed', '--first-seed', [CompletionResultType]::ParameterName, 'The first seed; the rest follow it')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Guide for the generators and solvers that use one')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--csv', '--csv', [CompletionResultType]::ParameterName, 'Print comma-separated values')
            [CompletionResult]::new('-P', '-P ', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('--show-perimeter', '--show-perimeter', [CompletionResultType]::ParameterName, 'Draw maze bound (perimeter)')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;help' {
            [CompletionResult]::new('gui', 'gui', [CompletionResultType]::ParameterValue, 'Open the window (the default)')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Export a Maze as SVG, PNG or GIF, without opening a window')
            [CompletionResult]::new('generate', 'generate', [CompletionResultType]::ParameterValue, 'Generate a maze file, without opening a window')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Solve a maze file and print statistics, without opening a window')
            [CompletionResult]::new('compare', 'compare', [CompletionResultType]::ParameterValue, 'Compare generators or solvers over many seeded mazes')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;help;gui' {
            break
        }
        'amazeing;help;export' {
            break
        }
        'amazeing;help;generate' {
            break
        }
        'amazeing;help;solve' {
            break
        }
        'amazeing;help;compare' {
            break
        }
        'amazeing;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
