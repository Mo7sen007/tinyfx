// @tinyfx/runtime — barrel export
export { signal, effect, type EffectHandle } from "./signals.js";
export { registerInstance, destroyNode } from "./each.js";
export { bindText, bindInnerHTML, bindAttr, bindClass } from "./dom.js";
export {
  createHttp,
  isHttpError,
  isTimeoutError,
  isParseError,
} from "./http.js";
export type {
  HttpConfig,
  HttpError,
  RequestOptions,
  RequestInterceptor,
  ResponseInterceptor,
} from "./http.js";

// New decoupled APIs
export { registerComponent, getComponentFactory, mountComponentByName, mountComponentsIn, mountComponents } from "./registry.js";
export { registerPage, getPageModule, runPageInit } from "./page-registry.js";
export { markMounted, isMounted } from "./mount-state.js";
export { matchPath, splitPath } from "./router/path-matcher.js";
export type { RouteDef } from "./router/path-matcher.js";
export { init } from "./init.js";
export type { InitConfig } from "./init.js";

// Keep existing router exports
export { getParam, getParams, navigate, goBack } from "./router/index.js";
export { onMount, onDestroy } from "./router/lifecycle.js";
export type { TinyFxContext } from "./context.js";
export type { RouteMap, RouteMeta } from "./router/index.js";
