/**
 * Universal Motion DNA — shared motion identity (tokens + profiles) across projects.
 * The data comes from `presets/profiles.json`, shared with the Rust runtime.
 */
import { type Easing } from "../math/easing.ts";
import { type SpringParams } from "../math/spring.ts";
import type { MotionProfileData } from "./types.ts";
export type ProfileName = "minimal" | "professional" | "cinematic" | "dynamic" | "fluid" | "sport" | "elegant" | "ultraResponsive" | "singularity";
export declare const PROFILE_NAMES: ProfileName[];
export type SpringTokenName = "snappy" | "standard" | "gentle" | "bouncy";
export type DurationTokenName = "instant" | "fast" | "normal" | "slow" | "page";
export type EasingTokenName = "standard" | "enter" | "exit";
export declare class MotionDNA {
    readonly name: string;
    readonly data: MotionProfileData;
    constructor(name: string, data: MotionProfileData);
    static profile(name?: ProfileName | string): MotionDNA;
    /** Creates a custom profile by overriding fields of a base profile. */
    static custom(base: ProfileName, overrides: Partial<MotionProfileData>, name?: string): MotionDNA;
    static fromJSON(json: string | {
        name?: string;
        data: MotionProfileData;
    }): MotionDNA;
    toJSON(): {
        name: string;
        data: MotionProfileData;
    };
    validate(): void;
    spring(name?: SpringTokenName): SpringParams;
    /** Milliseconds. */
    duration(name?: DurationTokenName): number;
    easing(name?: EasingTokenName): Easing;
    /** Context-aware duration growing logarithmically with travelled distance (px). */
    durationForDistance(baseMs: number, distance: number): number;
    /** CSS custom properties so plain CSS transitions can share the same identity. */
    cssVariables(prefix?: string): Record<string, string>;
    /** Applies the CSS variables to an element (default: document root). Does not touch colours or fonts. */
    applyCssVariables(target?: HTMLElement): void;
}
export declare const REDUCED_MOTION_POLICY: {
    strategy: string;
    maxDuration: number;
    allowSpatial: boolean;
    allowParallax: boolean;
    allowParticles: boolean;
    allowScale: boolean;
};
