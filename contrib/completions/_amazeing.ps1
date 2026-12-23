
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
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('build', 'build', [CompletionResultType]::ParameterValue, 'Open the window on Build')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Open the window on Solve')
            [CompletionResult]::new('generate', 'generate', [CompletionResultType]::ParameterValue, 'Write a new maze file, without opening a window')
            [CompletionResult]::new('report', 'report', [CompletionResultType]::ParameterValue, 'Solve a maze file and print statistics, without opening a window')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map, without opening a window')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the shapes, generators, solvers or themes, with what each is')
            [CompletionResult]::new('theme-preview', 'theme-preview', [CompletionResultType]::ParameterValue, 'Draw a theme preview as SVG, without opening a window')
            [CompletionResult]::new('shape-preview', 'shape-preview', [CompletionResultType]::ParameterValue, 'Draw a shape preview as SVG, without opening a window')
            [CompletionResult]::new('maze-preview', 'maze-preview', [CompletionResultType]::ParameterValue, 'Draw a maze preview as SVG, without opening a window')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;build' {
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'A cell shape, such as square, hexagon or deltoidal')
            [CompletionResult]::new('--wrap', '--wrap', [CompletionResultType]::ParameterName, 'Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle')
            [CompletionResult]::new('--weave', '--weave', [CompletionResultType]::ParameterName, 'Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)')
            [CompletionResult]::new('--floors', '--floors', [CompletionResultType]::ParameterName, 'Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)')
            [CompletionResult]::new('--outline', '--outline', [CompletionResultType]::ParameterName, 'Cut the grid to a built-in shape (flat grids of one floor)')
            [CompletionResult]::new('--text', '--text', [CompletionResultType]::ParameterName, 'Cut the grid to these letters, at most 24 (flat grids of one floor)')
            [CompletionResult]::new('--symmetry', '--symmetry', [CompletionResultType]::ParameterName, 'Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids of one floor; not every shape can)')
            [CompletionResult]::new('--stairs', '--stairs', [CompletionResultType]::ParameterName, 'Stairs between each floor and the next')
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
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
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
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;generate' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Maze file to write')
            [CompletionResult]::new('--shape', '--shape', [CompletionResultType]::ParameterName, 'A cell shape, such as square, hexagon or deltoidal')
            [CompletionResult]::new('--wrap', '--wrap', [CompletionResultType]::ParameterName, 'Join the left and right edges (horizontal: a cylinder) or all four (both: a torus); square, hexagon and triangle')
            [CompletionResult]::new('--weave', '--weave', [CompletionResultType]::ParameterName, 'Lay tunnels under about this percent of straight passages, so passages cross (flat square and hexagon grids)')
            [CompletionResult]::new('--floors', '--floors', [CompletionResultType]::ParameterName, 'Stack this many floors of the maze, joined by stairs (flat square and hexagon grids)')
            [CompletionResult]::new('--outline', '--outline', [CompletionResultType]::ParameterName, 'Cut the grid to a built-in shape (flat grids of one floor)')
            [CompletionResult]::new('--text', '--text', [CompletionResultType]::ParameterName, 'Cut the grid to these letters, at most 24 (flat grids of one floor)')
            [CompletionResult]::new('--symmetry', '--symmetry', [CompletionResultType]::ParameterName, 'Make one half and copy it onto the other: left to right in a mirror, or turned half way round (whole, flat grids of one floor; not every shape can)')
            [CompletionResult]::new('--stairs', '--stairs', [CompletionResultType]::ParameterName, 'Stairs between each floor and the next')
            [CompletionResult]::new('--rows', '--rows', [CompletionResultType]::ParameterName, 'Rows of the area to cover')
            [CompletionResult]::new('--cols', '--cols', [CompletionResultType]::ParameterName, 'Columns of the area to cover')
            [CompletionResult]::new('--generator', '--generator', [CompletionResultType]::ParameterName, 'generator')
            [CompletionResult]::new('--seed', '--seed', [CompletionResultType]::ParameterName, 'Repeat a maze: the same seed and settings give the same result')
            [CompletionResult]::new('--difficulty', '--difficulty', [CompletionResultType]::ParameterName, 'Try up to 32 seeds, from --seed on, for a maze of this difficulty, walked from the middle to the farthest cell')
            [CompletionResult]::new('--count', '--count', [CompletionResultType]::ParameterName, 'Mazes to make, from --seed on, one seed each; more than one needs a .pdf --output')
            [CompletionResult]::new('--paper', '--paper', [CompletionResultType]::ParameterName, 'Paper size of a .pdf output')
            [CompletionResult]::new('--per-page', '--per-page', [CompletionResultType]::ParameterName, 'Mazes across and down each page of a .pdf output, as COLSxROWS (1 to 6 each)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--solution', '--solution', [CompletionResultType]::ParameterName, 'Add pages with each maze''s route from start to goal after the mazes of a .pdf output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;report' {
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'start')
            [CompletionResult]::new('--goal', '--goal', [CompletionResultType]::ParameterName, 'goal')
            [CompletionResult]::new('--solver', '--solver', [CompletionResultType]::ParameterName, 'solver')
            [CompletionResult]::new('--heuristic', '--heuristic', [CompletionResultType]::ParameterName, 'Heuristic for a solver that uses one')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print JSON: one object with every figure')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;export' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, '.svg, .png, .gif or .pdf file to write, or .txt for a micromouse map')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, '.svg, .png, .gif or .pdf file to write, or .txt for a micromouse map')
            [CompletionResult]::new('--wall-width', '--wall-width', [CompletionResultType]::ParameterName, 'How thick thin walls are, in pixels: 0.5 to 10')
            [CompletionResult]::new('--effects', '--effects', [CompletionResultType]::ParameterName, 'Effects to draw into a GIF, comma-separated: torch, ripple (as colour), trail, reveal, flow, frontier, backtrack, beacon, calm; pop moves cells and is left out')
            [CompletionResult]::new('--strength', '--strength', [CompletionResultType]::ParameterName, 'How far the effects reach and how strong they are: 0.5 to 2.0')
            [CompletionResult]::new('--start', '--start', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to start from')
            [CompletionResult]::new('--goal', '--goal', [CompletionResultType]::ParameterName, 'Zero-based ROW,COL cell to reach')
            [CompletionResult]::new('--paper', '--paper', [CompletionResultType]::ParameterName, 'Paper size of a .pdf output')
            [CompletionResult]::new('--per-page', '--per-page', [CompletionResultType]::ParameterName, 'Mazes across and down each page of a .pdf output, as COLSxROWS (1 to 6 each)')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--thin-walls', '--thin-walls', [CompletionResultType]::ParameterName, 'Draw passages as cells and walls as lines between them')
            [CompletionResult]::new('--walls-only', '--walls-only', [CompletionResultType]::ParameterName, 'Draw only walls, using the passage cell colors')
            [CompletionResult]::new('--no-seam-marks', '--no-seam-marks', [CompletionResultType]::ParameterName, 'Leave out the bars that mark passages across a wrapped grid''s joined edges')
            [CompletionResult]::new('--solution', '--solution', [CompletionResultType]::ParameterName, 'Add pages with each maze''s route from start to goal after the mazes of a .pdf output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help (see more with ''--help'')')
            break
        }
        'amazeing;list' {
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Print JSON: an array of objects')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;theme-preview' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'With FILE, the SVG to write; without it, the folder [default: docs/assets/themes]')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'With FILE, the SVG to write; without it, the folder [default: docs/assets/themes]')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--here', '--here', [CompletionResultType]::ParameterName, 'Write into the current folder instead')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;shape-preview' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'With SHAPE, the SVG to write; without it, the folder [default: docs/assets/shapes]')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'With SHAPE, the SVG to write; without it, the folder [default: docs/assets/shapes]')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--here', '--here', [CompletionResultType]::ParameterName, 'Write into the current folder instead')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;maze-preview' {
            [CompletionResult]::new('-o', '-o', [CompletionResultType]::ParameterName, 'With MAZE, the SVG to write; without it, the folder [default: docs/assets/mazes]')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'With MAZE, the SVG to write; without it, the folder [default: docs/assets/mazes]')
            [CompletionResult]::new('-C', '-C ', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--colors', '--colors', [CompletionResultType]::ParameterName, 'Color file (.toml) path')
            [CompletionResult]::new('--here', '--here', [CompletionResultType]::ParameterName, 'Write into the current folder instead')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Print no notes, and no seed after `generate`; errors still show')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'amazeing;help' {
            [CompletionResult]::new('build', 'build', [CompletionResultType]::ParameterValue, 'Open the window on Build')
            [CompletionResult]::new('solve', 'solve', [CompletionResultType]::ParameterValue, 'Open the window on Solve')
            [CompletionResult]::new('generate', 'generate', [CompletionResultType]::ParameterValue, 'Write a new maze file, without opening a window')
            [CompletionResult]::new('report', 'report', [CompletionResultType]::ParameterValue, 'Solve a maze file and print statistics, without opening a window')
            [CompletionResult]::new('export', 'export', [CompletionResultType]::ParameterValue, 'Draw a maze as SVG, PNG, GIF or PDF, or write it as a micromouse map, without opening a window')
            [CompletionResult]::new('list', 'list', [CompletionResultType]::ParameterValue, 'List the shapes, generators, solvers or themes, with what each is')
            [CompletionResult]::new('theme-preview', 'theme-preview', [CompletionResultType]::ParameterValue, 'Draw a theme preview as SVG, without opening a window')
            [CompletionResult]::new('shape-preview', 'shape-preview', [CompletionResultType]::ParameterValue, 'Draw a shape preview as SVG, without opening a window')
            [CompletionResult]::new('maze-preview', 'maze-preview', [CompletionResultType]::ParameterValue, 'Draw a maze preview as SVG, without opening a window')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'amazeing;help;build' {
            break
        }
        'amazeing;help;solve' {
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
        'amazeing;help;list' {
            break
        }
        'amazeing;help;theme-preview' {
            break
        }
        'amazeing;help;shape-preview' {
            break
        }
        'amazeing;help;maze-preview' {
            break
        }
        'amazeing;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
