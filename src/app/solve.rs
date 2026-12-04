use crate::app::common::{exit_with, load_maze, load_scheme, resolve_node};
use crate::cli::{AmazeingArgs, SolveArgs};
use crate::engine::{SolveOptions, SolveReport, heat, maze_stats, ratio, solve_report};
use crate::file::write_atomically;
use crate::svg::to_svg;
use std::fs;

pub(super) fn run(global: &AmazeingArgs, args: SolveArgs) {
    if let Some(output) = &args.output
        && fs::canonicalize(output).is_ok_and(|output| fs::canonicalize(&args.maze).is_ok_and(|m| m == output))
    {
        exit_with("--output must not be the maze file itself");
    }
    let maze = load_maze(&args.maze);
    let scheme = load_scheme(global.colors.as_deref()).unwrap_or_default();
    let resolve = |at, flag| resolve_node(&maze, Some(at), flag).unwrap_or_else(|error| error.exit());
    let (Some(start), Some(end)) = (resolve(args.start, "--start"), resolve(args.end, "--end")) else {
        exit_with("--start and --end are required");
    };
    let options = SolveOptions {
        solver: args.solver,
        heuristic: args.heuristic.heuristic(),
        weight: args.weight,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
    };
    let report = solve_report(&maze, start, end, &options);
    if report.path.is_empty() {
        // Some solvers give up, or miss a route that is there.
        let there = if report.shortest > 0 { ", though there is one" } else { "" };
        exit_with(&format!("{} found no path from --start to --end{there}", args.solver));
    }
    if let Some(output) = &args.output {
        let levels = args
            .heatmap
            .map(|kind| heat(&maze, start, end, &options, kind))
            .unwrap_or_default();
        let svg = to_svg(&maze, &scheme, args.zoom, global.show_perimeter, &report.path, &levels);
        if let Err(error) = write_atomically(output, |temporary| fs::write(temporary, &svg)) {
            exit_with(&format!("could not write '{}': {error}", output.display()));
        }
    }
    let stats = maze_stats(&maze);
    print!("{}", describe(&report));
    println!("open cells     {}", stats.open);
    println!("dead ends      {}", stats.dead_ends);
    println!("junctions      {}", stats.junctions);
    println!("loops          {}", stats.loops);
    println!("corridor       {:.1}", stats.corridor_length());
    let solution = report.solution;
    println!("solution share {:.1}%", 100.0 * ratio(solution.cells, stats.open));
    println!("solution turns {}", solution.turns);
    println!("branches       {}", solution.branches);
}

fn describe(report: &SolveReport) -> String {
    let cost = report
        .cost
        .map(|(route, cheapest)| format!("route cost     {route}\ncheapest cost  {cheapest}\n"))
        .unwrap_or_default();
    format!(
        "path cells     {}\nshortest       {}\ncells visited  {}\ntime           {:.3} ms\n{cost}",
        report.path.len(),
        report.shortest,
        report.visited,
        report.elapsed.as_secs_f64() * 1000.0
    )
}
