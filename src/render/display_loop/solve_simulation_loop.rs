use crate::maze::{Maze, Node, Trace};
use crate::render::helper::{
    Shortcuts, SimulationAction, current_micros, display_all_paths, handle_mouse_click, solve_maze_stream,
    spawn_all_paths, take_a_snap,
};
use crate::render::scene::MazeScene;
use crate::render::{COLOR_SOURCE_RADIUS, FISHEYE_RADIUS, GRAVITY_WELL_RADIUS, LIGHT_RADIUS, SHOCKWAVE_RADIUS};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError};

use super::worker::{self, Event as SolveEvent};

pub(crate) async fn solve_simulation_loop(scene: &mut MazeScene, start: Option<Node>, end: Option<Node>) {
    let initial_maze = scene.maze.clone();
    let sources: &mut Vec<Node> = &mut start.into_iter().collect();
    let mut destination = end;
    if let Some(start) = start {
        scene.display_source(start);
    }
    if let Some(end) = end {
        scene.display_destination(end);
    }

    let mut solve_events: Option<Receiver<SolveEvent<Vec<Node>>>> = None;

    let mut current_trace: Trace = HashMap::new();
    let mut paths_events: Option<Receiver<Vec<Vec<Node>>>> = None;

    let mut trace_complete = false;
    let mut simulating = false;
    let mut paused = false;

    // The node currently acting as the torch / light source.
    // Updated to the frontier peak every time a step arrives.
    let mut light_center: Option<Node> = None;

    loop {
        let current_frame_start_time = current_micros();
        let shortcuts = Shortcuts::read();

        scene.clear_and_draw();

        if shortcuts.quit() {
            break;
        }

        let action = shortcuts.simulation_action(simulating, true);
        if action == SimulationAction::Reset {
            scene.maze = initial_maze.clone();
            scene.update();
            scene.restore_original_positions();
            sources.clear();
            destination = None;
            current_trace.clear();
            solve_events = None;
            paths_events = None;
            trace_complete = false;
            simulating = false;
            paused = false;
            light_center = None;
        }

        if let Some(receiver) = &paths_events {
            match receiver.try_recv() {
                Ok(found) => {
                    if let Some(source) = sources.first().copied()
                        && let Some(destination) = destination
                    {
                        display_all_paths(scene, &found, source, destination);
                    }
                    paths_events = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => paths_events = None,
            }
        }

        if simulating {
            if action == SimulationAction::TogglePause {
                paused = !paused;
            }

            if !paused
                && !trace_complete
                && let Some(receiver) = &solve_events
            {
                // Process a small burst of frames per render so UI stays responsive.
                for _ in 0..4 {
                    match receiver.try_recv() {
                        Ok(SolveEvent::Step(step)) => {
                            current_trace.iter().for_each(|(node, _)| {
                                if sources.first().is_none_or(|source| source.ne(node))
                                    && destination.is_some_and(|d| d.ne(node))
                                {
                                    scene.display_traversed(*node)
                                }
                            });

                            current_trace = step;

                            // Update light to the frontier (highest-rank node).
                            if let Some((peak, _)) = current_trace.iter().max_by_key(|(_, r)| *r) {
                                light_center = Some(*peak);
                            }

                            current_trace.iter().for_each(|(node, rank)| {
                                if sources.first().is_none_or(|source| source.ne(node))
                                    && destination.is_some_and(|d| d.ne(node))
                                {
                                    scene.display_visiting_gradient(*node, rank)
                                }
                            });
                        }
                        Ok(SolveEvent::Done(solution)) => {
                            trace_complete = true;
                            simulating = false;
                            solve_events = None;

                            current_trace.iter().for_each(|(node, _)| {
                                if sources.first().is_none_or(|source| source.ne(node))
                                    && destination.is_some_and(|d| d.ne(node))
                                {
                                    scene.display_traversed(*node)
                                }
                            });

                            if solution.is_empty() {
                                // no-op: peaks already flushed to traversed above
                            } else {
                                solution.iter().for_each(|node| {
                                    if sources.first().is_none_or(|source| source.ne(node))
                                        && destination.is_some_and(|d| d.ne(node))
                                    {
                                        scene.display_path(*node)
                                    }
                                });
                            }
                            if scene.context.all_paths
                                && let Some(source) = sources.first().copied()
                                && let Some(destination) = destination
                            {
                                paths_events = Some(spawn_all_paths(
                                    &scene.maze,
                                    source,
                                    destination,
                                    scene.context.max_paths,
                                ));
                            }
                            // Remove the light once solving is done.
                            light_center = None;
                            // Restore full brightness so the final result is clearly visible.
                            scene.restore_full_brightness();
                            scene.restore_original_positions();
                            break;
                        }
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            eprintln!("Maze solving worker stopped before completing; reset or retry the simulation.");
                            trace_complete = true;
                            simulating = false;
                            solve_events = None;
                            light_center = None;
                            scene.restore_full_brightness();
                            scene.restore_original_positions();
                            break;
                        }
                    }
                }
            }
        }

        // Selection is locked once a run has started or finished; reset unlocks it.
        if !simulating && !trace_complete && is_mouse_button_released(MouseButton::Left) {
            handle_mouse_click(scene, sources, &mut destination, mouse_position());
        }

        if !simulating
            && !trace_complete
            && !sources.is_empty()
            && let Some(source) = sources.first()
            && let Some(destination) = destination
            && action == SimulationAction::Start
        {
            current_trace.clear();
            let worker_maze: Maze = scene.maze.clone();
            let worker_source = *source;
            let worker_destination = destination;
            let worker_procedure = scene.context.procedure.clone();
            let worker_heuristic = scene.context.heuristic;
            let (rx, _worker) = worker::spawn(move |emit| {
                solve_maze_stream(
                    &worker_maze,
                    worker_source,
                    worker_destination,
                    &worker_procedure,
                    worker_heuristic,
                    emit,
                )
            });

            solve_events = Some(rx);
            trace_complete = false;
            simulating = true;
            paused = false;
            // Initialise light at the source so darkness is visible from frame 1.
            light_center = Some(*source);
        }

        // Apply colour effects in a single combined pass so torch, glow, and
        // chromatic-wave compose correctly (tint → dim → wave).
        let do_light = scene.context.effects.torch;
        let do_color_source = scene.context.effects.glow;
        let do_chromatic_wave = scene.context.effects.chromatic_wave;
        if (do_light || do_color_source || do_chromatic_wave)
            && let Some(center) = light_center
        {
            scene.apply_color_effects(
                center,
                LIGHT_RADIUS,
                COLOR_SOURCE_RADIUS,
                do_light,
                do_color_source,
                do_chromatic_wave,
                get_time() as f32,
            );
        }

        // Apply the fish-eye zoom effect while simulating.
        if scene.context.effects.fisheye
            && let Some(center) = light_center
        {
            scene.apply_fisheye(center, FISHEYE_RADIUS);
        }

        // Apply the gravity-well inward-pull effect while simulating.
        if scene.context.effects.gravity_well
            && let Some(center) = light_center
        {
            scene.apply_gravity_well(center, GRAVITY_WELL_RADIUS);
        }

        // Apply the shockwave-pulse distortion effect while simulating.
        if scene.context.effects.shockwave_pulse
            && let Some(center) = light_center
        {
            scene.apply_shockwave(center, SHOCKWAVE_RADIUS, get_time() as f32);
        }

        take_a_snap(scene, &shortcuts);

        scene.delay_till_next_frame(current_frame_start_time);

        next_frame().await
    }
}
