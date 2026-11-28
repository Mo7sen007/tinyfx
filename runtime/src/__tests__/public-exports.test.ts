import { describe, it, expect } from "vitest";
import * as runtime from "../index";
import { isHttpError, isTimeoutError, isParseError } from "../index";

// The public documentation tells users to import these guards from
// `@tinyfx/runtime`. This test locks the barrel export so the documented
// import path can never silently regress.
describe("public barrel exports", () => {
  it("exports the HTTP error guards", () => {
    expect(typeof runtime.isHttpError).toBe("function");
    expect(typeof runtime.isTimeoutError).toBe("function");
    expect(typeof runtime.isParseError).toBe("function");
  });

  it("guards narrow each error kind", () => {
    expect(isHttpError({ kind: "http", status: 404 })).toBe(true);
    expect(isHttpError({ kind: "timeout" })).toBe(false);

    expect(isTimeoutError({ kind: "timeout", timeout: 1000 })).toBe(true);
    expect(isTimeoutError({ kind: "http" })).toBe(false);

    expect(isParseError({ kind: "parse", message: "bad" })).toBe(true);
    expect(isParseError({ kind: "timeout" })).toBe(false);
  });

  it("exports bindInnerHTML alongside the other DOM helpers", () => {
    expect(typeof runtime.bindInnerHTML).toBe("function");
  });
});
