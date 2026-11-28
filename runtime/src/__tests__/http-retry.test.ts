import { describe, it, expect, vi, afterEach } from "vitest";
import { createHttp } from "../http/http";

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("createHttp retry policy", () => {
  it("does not send a request when the signal is already aborted", async () => {
    const fetchSpy = vi.fn();
    vi.stubGlobal("fetch", fetchSpy);

    const controller = new AbortController();
    controller.abort();

    const http = createHttp({ baseUrl: "/api", retries: 3, retryDelay: 1 });

    await expect(http.get("/slow", { signal: controller.signal })).rejects.toBeTruthy();
    expect(fetchSpy).toHaveBeenCalledTimes(0);
  });

  it("does not retry a request cancelled mid-flight", async () => {
    const controller = new AbortController();
    const fetchSpy = vi.fn().mockImplementation(() => {
      controller.abort();
      return Promise.reject(new DOMException("Aborted", "AbortError"));
    });
    vi.stubGlobal("fetch", fetchSpy);

    const http = createHttp({ baseUrl: "/api", retries: 3, retryDelay: 1 });

    await expect(http.get("/slow", { signal: controller.signal })).rejects.toBeTruthy();

    // A cancelled request must be attempted exactly once, not 1 + retries.
    expect(fetchSpy).toHaveBeenCalledTimes(1);
  });

  it("retries 5xx responses up to the configured limit", async () => {
    const fetchSpy = vi.fn().mockResolvedValue(
      new Response("nope", { status: 500, statusText: "Server Error" }),
    );
    vi.stubGlobal("fetch", fetchSpy);

    const http = createHttp({ baseUrl: "/api", retries: 1, retryDelay: 1 });

    await expect(http.get("/boom")).rejects.toBeTruthy();
    expect(fetchSpy).toHaveBeenCalledTimes(2);
  });

  it("does not retry 4xx responses", async () => {
    const fetchSpy = vi.fn().mockResolvedValue(
      new Response("nope", { status: 404, statusText: "Not Found" }),
    );
    vi.stubGlobal("fetch", fetchSpy);

    const http = createHttp({ baseUrl: "/api", retries: 3, retryDelay: 1 });

    await expect(http.get("/missing")).rejects.toBeTruthy();
    expect(fetchSpy).toHaveBeenCalledTimes(1);
  });
});
