/**
 * Smart Frame Scheduler (web). Work is split into phases executed in order every frame:
 * `input → update → read → write → post`. Reads are batched before writes to avoid layout
 * thrashing; keyed tasks replace pending tasks with the same key (obsolete work is dropped);
 * deferrable tasks are postponed when the frame budget is exhausted (with a starvation guard).
 */
export type Phase = "input" | "update" | "read" | "write" | "post";
export type TaskPriority = "input" | "interaction" | "animation" | "normal" | "decorative" | "idle";
export declare const PRIORITY_ORDER: Record<TaskPriority, number>;
export interface ScheduleOptions {
    priority?: TaskPriority;
    /** Tasks with the same key replace each other until executed. */
    key?: string;
}
export declare class FrameScheduler {
    private queues;
    private keyed;
    maxDeferrals: number;
    droppedObsolete: number;
    deferred: number;
    /** Called when work is scheduled (the engine uses it to request a frame). */
    onSchedule: (() => void) | null;
    schedule(phase: Phase, fn: (budgetLeftMs: number) => void, opts?: ScheduleOptions): () => void;
    get pending(): number;
    /** Runs one phase. `remaining()` returns the frame budget left in ms. */
    run(phase: Phase, remaining: () => number): {
        executed: number;
        deferred: number;
    };
    clear(): void;
}
/** Errors in user callbacks must never stop the frame loop. */
export declare function reportError(err: unknown): void;
