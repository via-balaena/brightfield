# Readings Noticed During Implementation

This file records an additional point noticed while implementing `l5.py`, without modifying the five pre-code files in `readings/`.

---

## Operation `id.check-collisions` (Section B.4.2)

### Point 4: Early collision before an invalid later element in `dictionaries`
- **Quote:** "Operation `id.check-collisions` (Section B.13): the input is an object with exactly one key, `dictionaries`, an array of objects, each with exactly the keys `dict_id`, a string, and `weights_hash`, 64 lowercase hex characters. The result is `{"outcome": "reject"}` when two of them collide (rule `id.collision`), with the dictionary IDs compared as strings, and `{"outcome": "accept"}` otherwise."
- **Readings:**
  - **Reading A:** The entire `dictionaries` array must satisfy the input specification before the operation evaluates collisions. If elements 0 and 1 collide, while element 2 has an invalid `weights_hash` (not 64 lowercase hex characters) or an extra key, the input as a whole is not valid input for `id.check-collisions`, so the result is `{"invalid_input": true}`.
  - **Reading B:** A single left-to-right pass validates each element and checks collisions simultaneously, returning `{"outcome": "reject"}` on elements 0 and 1 without inspecting element 2.
- **Differentiating input:** For `id.check-collisions`, `{"dictionaries": [{"dict_id": "d1", "weights_hash": "0000000000000000000000000000000000000000000000000000000000000000"}, {"dict_id": "d1", "weights_hash": "1111111111111111111111111111111111111111111111111111111111111111"}, {"dict_id": "d2", "weights_hash": "not-a-hash"}]}`. Reading A returns `{"invalid_input": true}`; Reading B returns `{"outcome": "reject"}`.
- **Chosen reading and why:** **Reading A.** An operation's result is only defined when the whole JSON value passed as its input satisfies the operation's input specification. Reading B is dismissed.

---

## `rule:id.site` (Section B.4.3)

### Point 2: Single-letter hook names in `<layer>.<hook>`
- **Quote:** "Site `<layer>.<hook>`: ASCII digits, then `.`, then a lowercase ASCII letter followed by lowercase letters, digits and `_`."
- **Readings:**
  - **Reading A:** "a lowercase ASCII letter followed by lowercase letters, digits and `_`" allows zero or more trailing characters (`[a-z][a-z0-9_]*`), matching `rule:id.name` (`[a-z0-9][a-z0-9.-]*`) and `rule:id.arch` (`[a-z][a-z0-9]*`). Thus `"00.a"` has the `<layer>.<hook>` syntactic form and is rejected as `"malformed"` because `"00"` breaks `rule:id.number`.
  - **Reading B:** "followed by" requires at least one additional character (`[a-z][a-z0-9_]+`), so `"00.a"` is not of the `<layer>.<hook>` form and falls into `rule:id.site-reserved` (`"unsupported"`). (Note that with a valid layer such as `"0.a"`, both readings yield `"unsupported"`.)
- **Differentiating input:** For `id.parse-feature`, `{"text": "m@0123456/00.a/relu-1k-s0-h5-0123456789ab:0"}`. Reading A returns `{"outcome": "reject", "reason": "malformed"}`; Reading B returns `{"outcome": "reject", "reason": "unsupported"}`.
- **Chosen reading and why:** **Reading A.** Throughout Section B.4, "starting with X / X followed by Y" denotes `[X][Y]*` (one or more characters in total), as made explicit by `rule:id.name`'s parenthetical `[a-z0-9][a-z0-9.-]*`. Reading B is dismissed.

