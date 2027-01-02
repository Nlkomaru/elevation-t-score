import { describe, expect, it } from "vite-plus/test";
import {
  localizeRows,
  parseRankingQuery,
  parseTop,
  selectRows,
} from "../src/router.ts";

describe("router query helpers", () => {
  it("accepts positive ASCII integers and rejects invalid inputs", () => {
    expect(parseTop("1")).toBe(1);
    expect(parseTop("002")).toBe(2);
    expect(parseTop("999999999999999999999999999999")).toBe(Number.MAX_SAFE_INTEGER);
    for (const invalid of ["", "0", "00", "+1", "-1", "1.2", " 1", "1 ", "１"]) {
      expect(parseTop(invalid)).toBeNull();
    }
  });

  it("validates ranking queries", () => {
    const empty = parseRankingQuery(new URLSearchParams("other=1&other=2"));
    expect(empty).toEqual({ selection: { type: "top", top: null }, language: null });

    const limited = parseRankingQuery(new URLSearchParams("other=bad&top=002&language=ja_JP"));
    expect(limited).toEqual({ selection: { type: "top", top: 2 }, language: "ja_JP" });

    expect(parseRankingQuery(new URLSearchParams("top=2&top=2")).error).toBeTruthy();
    expect(parseRankingQuery(new URLSearchParams("university=a&top=1")).error).toBeTruthy();
    expect(parseRankingQuery(new URLSearchParams("university=a&university=a")).error).toBeTruthy();
    expect(parseRankingQuery(new URLSearchParams("language=ja-JP")).error).toBeTruthy();
    expect(parseRankingQuery(new URLSearchParams("language=ja_JP&language=en_US")).error).toBeTruthy();
  });

  it("selects and localizes rows", () => {
    const rows = [
      { university_id: "a", name: { ja: "大学A", en: "Univ A" } },
      { university_id: "b", name: { ja: "大学B", en: "Univ B" } },
    ];
    expect(selectRows({ type: "top", top: 1 }, rows)).toHaveLength(1);
    expect(selectRows({ type: "university", id: "b" }, rows)?.[0].university_id).toBe("b");
    expect(selectRows({ type: "university", id: "missing" }, rows)).toBeNull();
    expect(localizeRows(rows, "en_US")[0].display_name).toBe("Univ A");
    expect(localizeRows(rows, "ja_JP")[1].display_name).toBe("大学B");
    expect("display_name" in localizeRows(rows, null)[0]).toBe(false);
  });
});
