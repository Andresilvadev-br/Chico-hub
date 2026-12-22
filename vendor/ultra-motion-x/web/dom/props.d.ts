/** DOM property model: classification, parsing and formatting of animatable values. */
import { type Rgba } from "../math/color.ts";
export declare const TRANSFORM_PROPS: readonly ["x", "y", "z", "translateX", "translateY", "translateZ", "scale", "scaleX", "scaleY", "rotate", "rotateX", "rotateY", "rotateZ", "skewX", "skewY", "transformPerspective"];
export type TransformProp = (typeof TRANSFORM_PROPS)[number];
export declare const FILTER_PROPS: readonly ["blur", "brightness", "contrast", "saturate", "grayscale", "hueRotate", "sepia", "invert"];
export type FilterProp = (typeof FILTER_PROPS)[number];
export declare const COLOR_PROPS: Set<string>;
export type PropKind = "transform" | "filter" | "opacity" | "color" | "css" | "var";
export declare function canonical(prop: string): string;
export declare function kindOf(prop: string): PropKind;
export declare function defaultUnit(prop: string): string;
export declare function identityValue(prop: string): number;
export interface NumericValue {
    value: number;
    unit: string;
}
/** Parses numbers and `"<number><unit>"`. Returns null for non-numeric strings. */
export declare function parseNumeric(input: number | string, prop: string): NumericValue | null;
export declare function parseColorValue(input: string | number): Rgba | null;
export declare function kebab(prop: string): string;
/** Fixed composition order for transforms (documented & shared with umx-render). */
export declare function composeTransform(get: (p: string) => NumericValue | undefined): string;
export declare function composeFilter(get: (p: string) => NumericValue | undefined): string;
