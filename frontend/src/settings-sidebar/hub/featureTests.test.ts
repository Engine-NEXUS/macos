import { describe, expect, it, vi } from "vitest";
import { FEATURES } from "./featureRegistry";
import { FEATURE_TESTS, runFullCheck, runTest } from "./featureTests";
import readiness from "./featureReadiness.json";
import map from "./featureReadiness.map.json";

describe("feature tests (macOS)", () => {
  it("every test and readiness id is a registry row", () => {
    const ids = new Set(FEATURES.map((f) => f.id));
    for (const id of [...Object.keys(FEATURE_TESTS), ...Object.keys(readiness), ...Object.keys(map)]) expect(ids.has(id)).toBe(true);
  });

  it("the Agent Island preview test uses the now-registered native command", async () => {
    const inv = vi.fn().mockResolvedValue(undefined);
    const r = await runTest(inv, "agent-monitor", () => 5);
    expect(inv).toHaveBeenCalledWith("agent_island_preview");
    expect(r.status).toBe("OK");
  });

  it("a feature with no test at all is an honest SKIP, never a fake OK", async () => {
    const r = await runTest(vi.fn(), "autostart", () => 5);
    expect(r).toEqual({ status: "SKIP", detail: "No test available for this feature on macOS yet.", at: 5 });
  });

  it("a failing command is a FAIL with its message", async () => {
    const r = await runTest(vi.fn().mockRejectedValue(new Error("no bridge")), "wake-sound", () => 1);
    expect(r.status).toBe("FAIL");
    expect(r.detail).toBe("no bridge");
  });

  it("a supported test uses a command that exists on macOS", async () => {
    const inv = vi.fn().mockResolvedValue({ ok: true });
    const r = await runTest(inv, "mic-keepalive", () => 1);
    expect(inv).toHaveBeenCalledWith("mic_self_test");
    expect(r.status).toBe("OK");
  });

  it("full check calls the audit command, now available on macOS", async () => {
    const inv = vi.fn().mockResolvedValue({ timestamp: "t", items: [], allHealthy: true });
    const report = await runFullCheck(inv);
    expect(inv).toHaveBeenCalledWith("run_system_audit");
    expect(report.allHealthy).toBe(true);
  });
});
