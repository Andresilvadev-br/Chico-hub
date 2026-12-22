/**
 * @ultra-motion-x/web — public API.
 * Framework-agnostic; no dependency on React or any UI framework.
 */
export const VERSION = "1.0.0";
// Adaptive, accessibility, telemetry
export { Accessibility } from "./a11y/accessibility.js";
export { diagnose, MotionAutotuner, score } from "./adaptive/autotune.js";
export { adaptProfile, CancellationModule, MotionIntelligence, TempoModule, } from "./adaptive/intelligence.js";
export { PowerMonitor, powerPolicy } from "./adaptive/power.js";
// Runtime
export { createDefaultDriver, ManualDriver } from "./core/driver.js";
export { configureEngine, createEngine, Engine, getEngine, } from "./core/engine.js";
export { DEFAULT_FIDELITY, FidelityController, fidelitySettings, } from "./core/fidelity.js";
export { Generator, preservesVelocity } from "./core/generator.js";
export { arbitrationStats, MotionValue, motionValue, ValueAnimation, } from "./core/motion-value.js";
export { RefreshEstimator, snapRate } from "./core/refresh.js";
export { FrameScheduler } from "./core/scheduler.js";
export { resolveSpec, resolveSpring } from "./core/spec.js";
export { distribution, percentile } from "./core/stats.js";
// DOM
export { animate, motionValueOf, set, stagger, stop, } from "./dom/animate.js";
export { ElementTarget } from "./dom/element-target.js";
// Graph & orchestration
export { graphDefFromPlan, graphFromPlan, MotionGraph, validateGraph, } from "./graph/motion-graph.js";
// Interaction
export { drag } from "./interaction/drag.js";
export { hover, magnetic, press, } from "./interaction/feedback.js";
export { gestures } from "./interaction/gestures.js";
export { gamepadNavigation, rovingFocus } from "./interaction/navigation.js";
export { PointerTracker } from "./interaction/pointer.js";
export { predictIntent, predictPosition, projectRelease } from "./interaction/predict.js";
// Living interface
export { exitAndRemove, LayoutTracker, layoutTransition } from "./living/layout.js";
export { interpolatePath, morphContainer, morphPath, pathsCompatible } from "./living/morph.js";
export { animateShared, captureShared, sharedTransition, viewTransition } from "./living/shared.js";
export { depthStack, parallax, tilt } from "./living/spatial.js";
export { formatColor, mixColor, parseColor } from "./math/color.js";
export { Decay, decayFromRate } from "./math/decay.js";
// Math & physics
export { applyEasing, cubicBezier, easingToCss, namedEasing, resolveEasing, } from "./math/easing.js";
export { classifyIntent, magneticOffset, magneticOffset2D, rubberBand, rubberBandClamp, selectSnapPoint, VelocityTracker, } from "./math/gesture.js";
export { Inertia } from "./math/inertia.js";
export { Keyframes } from "./math/keyframes.js";
export { dampingRatio, fromDurationBounce, fromResponse, MotionError, naturalFrequency, Spring, springParams, } from "./math/spring.js";
export { choreograph, MotionGroup, parallel, race, sequence, Timeline, timeline, } from "./orchestration/timeline.js";
// Particles & Time Machine
export { CpuParticles, ParticleSystem, wasmParticleBackend, } from "./particles/particles.js";
export { expand, loadingPulse, openWindow, presets, scrollToY, tabIndicator } from "./presets/library.js";
export { autoEnhance } from "./semantic/auto.js";
export { attachInteraction, closeDialog, detectRole, enter, exit, openDialog, progressTo, } from "./semantic/semantic.js";
export { compareReports, Telemetry } from "./telemetry/telemetry.js";
export { compareRecordings, detectAnomalies, MotionPlayer, MotionRecorder, replayScenario, } from "./timemachine/time-machine.js";
// Motion DNA, semantics, presets
export { MotionDNA, PROFILE_NAMES } from "./tokens/dna.js";
