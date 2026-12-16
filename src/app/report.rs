use crate::app::common::{exit_with, load_maze, note, resolve_node};
use crate::cli::ReportArgs;
use crate::engine::{DEFAULT_WEIGHT, SolveOptions, SolveReport, maze_stats, rate, ratio, solve_report};
use serde_json::json;

pub(super) fn run(args: ReportArgs) {
    let maze = load_maze(&args.maze);
    let resolve = |at, flag| resolve_node(&maze, Some(at), flag).unwrap_or_else(|error| error.exit());
    let (Some(start), Some(goal)) = (resolve(args.start, "--start"), resolve(args.goal, "--goal")) else {
        exit_with("--start and --goal are required");
    };
    let options = SolveOptions {
        solver: args.solver,
        heuristic: args.heuristic.kind(),
        weight: DEFAULT_WEIGHT,
        all_paths: false,
        max_paths: 0,
        heatmap: None,
        show_landmarks: false,
    };
    let report = solve_report(&maze, start, goal, &options);
    if report.path.is_empty() {
        // Some solvers give up, or miss a route that is there.
        let there = if report.shortest > 0 { ", though there is one" } else { "" };
        exit_with(&format!("{} found no path from --start to --goal{there}", args.solver));
    }
    let guided = args.solver.row().heuristic;
    if guided && !args.heuristic.safe_for(&maze) {
        note(&format!(
            "note: {} may overestimate on {}, so the route may not be the cheapest",
            args.heuristic, maze.unit_shape
        ));
    }
    let stats = maze_stats(&maze);
    let solution = &report.solution;
    let difficulty = rate(&maze, start, goal);
    if args.json {
        let mut object = json!({
            "solver": args.solver.to_string(),
            "path_cells": report.path.len(),
            "shortest": report.shortest,
            "cells_visited": report.visited,
            "time_ms": report.elapsed.as_secs_f64() * 1000.0,
            "open_cells": stats.open,
            "dead_ends": stats.dead_ends,
            "junctions": stats.junctions,
            "loops": stats.loops,
            "corridor": stats.corridor_length(),
            "solution_share": 100.0 * ratio(solution.cells, stats.open),
            "solution_turns": solution.turns,
            "branches": solution.branches,
        });
        if guided {
            object["heuristic"] = json!(args.heuristic.to_string());
        }
        if let Some(time) = report.prepared {
            object["preparing_ms"] = json!(time.as_secs_f64() * 1000.0);
        }
        if let Some((route, cheapest)) = report.cost {
            object["route_cost"] = json!(route);
            object["cheapest_cost"] = json!(cheapest);
        }
        if let Some(difficulty) = &difficulty {
            object["difficulty"] =
                json!({ "level": difficulty.level.title().to_lowercase(), "score": difficulty.score });
        }
        println!("{object}");
        return;
    }
    if guided {
        println!("heuristic      {}", args.heuristic);
    }
    print!("{}", describe(&report));
    println!("open cells     {}", stats.open);
    println!("dead ends      {}", stats.dead_ends);
    println!("junctions      {}", stats.junctions);
    println!("loops          {}", stats.loops);
    println!("corridor       {:.1}", stats.corridor_length());
    println!("solution share {:.1}%", 100.0 * ratio(solution.cells, stats.open));
    println!("solution turns {}", solution.turns);
    println!("branches       {}", solution.branches);
    if let Some(difficulty) = difficulty {
        println!("difficulty     {difficulty}");
    }
}

fn describe(report: &SolveReport) -> String {
    let cost = report
        .cost
        .map(|(route, cheapest)| format!("route cost     {route}\ncheapest cost  {cheapest}\n"))
        .unwrap_or_default();
    let prepared = report
        .prepared
        .map(|time| format!("preparing      {:.3} ms\n", time.as_secs_f64() * 1000.0))
        .unwrap_or_default();
    format!(
        "path cells     {}\nshortest       {}\ncells visited  {}\ntime           {:.3} ms\n{prepared}{cost}",
        report.path.len(),
        report.shortest,
        report.visited,
        report.elapsed.as_secs_f64() * 1000.0
    )
}
