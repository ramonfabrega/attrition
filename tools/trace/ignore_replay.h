/* RON_IGNORE_BROKEN_REPLAY (item 5273, DECISIONS 188 §4, docs/ORACLE.md
 * "The `broken replay` report, ignored"): the tracer clicks the report's
 * Ignore Always before the game starts.
 *
 * `CommandPackage::process_group@0094a0c0`'s playback arm (`semaphore & 0x10`)
 * walks a group package's objects; a slot whose `objects[who][o]` is null is
 * reported through `Error::report` — a modal box, "broken replay" — unless the
 * site's own `ignore_always` byte is set, and either way the loop goes on to
 * the next object. The byte is written only by the box (Error::report takes
 * its address, `push 0xee12d7` at 0x94a4ca); nothing else in the executable
 * names it. Setting it at attach is the path a person replaying the file takes
 * once they click Ignore Always, and it is inert until the first report.
 *
 * Settled at the listing, not the decompiler's local: the export prints one
 * `::ignore_always` for both of the arm's reports, and they are two bytes —
 * 0xee12d7 for `broken replay` (cmp at 0x94a467) and 0xee12d5 for
 * `o >= objects.unit_mark[who]` (cmp at 0x94a53d). Only the first is set.
 * Both lie in `.data`'s zero-filled tail (raw 0xa4000 of 0x2dbfb0), so the
 * loader writes them zero and no initializer runs over them.
 *
 * The hook on the cmp (`K_REPLAY_NULL`) records each slot the arm skips: at
 * the cmp, ecx = who * 0x1c + 0x14 (the offset of `objects[who]`), [ebp+8]
 * points at the list entry's `o`, and [ebp-0x14] is its index. */

#define RVA_REPLAY_IGNORE 0xae12d7u /* VA 0xee12d7: the `broken replay` site's ignore_always */
#define RVA_REPLAY_TEST 0x54a467u   /* cmp byte [0xee12d7],0 */
#define RVA_REPLAY_PUSH 0x54a4cau   /* push 0xee12d7: Error::report's ignore_always argument */

static u32 g_replay_skips;
static u32 g_replay_set; /* 1 when attach found both sites and set the byte */

static int replay_sites_ok(void) {
    /* The test is hooked by now: its first byte is our jmp, the rest int3s,
     * so its address is checked off the hook's own expect table (a mismatch
     * there emitted I_HOOK_MISMATCH and left the cmp in place). The push is
     * read here. */
    const u8 *push = (const u8 *)(g_base + RVA_REPLAY_PUSH);
    const u8 *test = (const u8 *)(g_base + RVA_REPLAY_TEST);
    u32 want = g_base + RVA_REPLAY_IGNORE;
    int push_ok = push[0] == 0x68 && *(const u32 *)(push + 1) == want;
    int test_hooked = test[0] == 0xE9;
    return push_ok && test_hooked;
}

static void ignore_replay_attach(void) {
    u8 *b = (u8 *)(g_base + RVA_REPLAY_IGNORE);
    u8 before = *b;
    int ok = replay_sites_ok();
    if (ok) *b = 1, g_replay_set = 1;
    emit(K_INFO, I_IGNORE_REPLAY, RVA_REPLAY_IGNORE, before, *b, (u32)ok, 0);
}

static void ignore_replay_detach(void) {
    u8 *b = (u8 *)(g_base + RVA_REPLAY_IGNORE);
    emit(K_INFO, I_IGNORE_REPLAY, RVA_REPLAY_IGNORE, g_replay_set, *b, 2, g_replay_skips);
}

static void replay_null(u32 ecx, u32 ebp) {
    u32 who = (ecx - 0x14) / 0x1c;
    i32 o = *(const short *)*(const u32 *)(ebp + 8);
    u32 idx = *(const u32 *)(ebp - 0x14);
    g_replay_skips++;
    emit(K_INFO, I_REPLAY_SKIP, (u32)g_frame, who, (u32)o, idx, *(const u8 *)(g_base + RVA_REPLAY_IGNORE));
    flush();
}
