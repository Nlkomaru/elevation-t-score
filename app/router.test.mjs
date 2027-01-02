import assert from "node:assert/strict";
import test from "node:test";
import {
  localizeRows,
  parseRankingQuery,
  parseTop,
  selectRows,
} from "../src/router.mjs";

test("parseTop accepts positive ASCII integers and rejects invalid inputs", () => {
  assert.equal(parseTop("1"), 1);
  assert.equal(parseTop("002"), 2);
  assert.equal(parseTop("999999999999999999999999999999"), Number.MAX_SAFE_INTEGER);
  for (const invalid of ["", "0", "00", "+1", "-1", "1.2", " 1", "1 ", "１"]) {
    assert.equal(parseTop(invalid), null, `expected null for ${invalid}`);
  }
});

test("parseRankingQuery matches Rust validation rules", () => {
  const empty = parseRankingQuery(new URLSearchParams("other=1&other=2"));
  assert.deepEqual(empty, { selection: { type: "top", top: null }, language: null });

  const limited = parseRankingQuery(new URLSearchParams("other=bad&top=002&language=ja_JP"));
  assert.deepEqual(limited, { selection: { type: "top", top: 2 }, language: "ja_JP" });

  assert.ok(parseRankingQuery(new URLSearchParams("top=2&top=2")).error);
  assert.ok(parseRankingQuery(new URLSearchParams("university=a&top=1")).error);
  assert.ok(parseRankingQuery(new URLSearchParams("university=a&university=a")).error);
  assert.ok(parseRankingQuery(new URLSearchParams("language=ja-JP")).error);
  assert.ok(parseRankingQuery(new URLSearchParams("language=ja_JP&language=en_US")).error);
});

test("selectRows and localizeRows preserve fields and add display_name", () => {
  const rows = [
    { university_id: "a", name: { ja: "大学A", en: "Univ A" } },
    { university_id: "b", name: { ja: "大学B", en: "Univ B" } },
  ];
  assert.equal(selectRows({ type: "top", top: 1 }, rows).length, 1);
  assert.equal(selectRows({ type: "university", id: "b" }, rows)[0].university_id, "b");
  assert.equal(selectRows({ type: "university", id: "missing" }, rows), null);
  assert.equal(localizeRows(rows, "en_US")[0].display_name, "Univ A");
  assert.equal(localizeRows(rows, "ja_JP")[1].display_name, "大学B");
  assert.equal("display_name" in localizeRows(rows, null)[0], false);
});
