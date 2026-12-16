/* fast_playback_test.c — host verification of `fast_playback.h` (Lab A).
 *
 * Tests both the per-frame state machine and (when passed a `riseofnations.exe`
 * path on argv[1]) the PE byte-signature checks + negative mutation checks on
 * every verified site. */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef uint8_t u8;
typedef uint32_t u32;
typedef int32_t i32;

#include "fast_playback.h"

static int failed;

#define CHECK(cond, msg)                                                       \
    do {                                                                       \
        if (!(cond)) {                                                         \
            fprintf(stderr, "FAIL: %s\n", (msg));                              \
            failed = 1;                                                        \
        }                                                                      \
    } while (0)

static void test_state_machine(void) {
    FastPlaybackState st;
    memset(&st, 0, sizeof st);
    u32 speed = 2;
    u8 disp = 0;

    /* Refused when sites_ok == 0. */
    CHECK(fast_playback_step_state(&st, 20, GAME_SEM0_PLAYBACK, &speed, &disp, 1) == 0,
          "sites_ok=0 must not act");
    CHECK(speed == 2 && disp == 0, "sites_ok=0 must not mutate state");

    st.sites_ok = 1;

    /* Solo mode (bit 0x10 clear) must stay untouched. */
    CHECK(fast_playback_step_state(&st, 20, 0x00, &speed, &disp, 1) == 0,
          "solo mode must not act");
    CHECK(speed == 2 && disp == 0, "solo mode must not mutate speed or display");

    /* Playback mode, hide_scene = 0: sets playback_speed 2 -> 4, never hides. */
    u32 a0 = fast_playback_step_state(&st, 0, GAME_SEM0_PLAYBACK, &speed, &disp, 0);
    CHECK(a0 == FP_ACT_SPEED && speed == 4 && st.last_speed_before == 2 && st.speed_sets == 1,
          "playback frame 0 sets speed 2 -> 4");
    CHECK(disp == 0 && !st.scene_hidden, "hide_scene=0 keeps display_mode");

    /* Subsequent frames are idempotent. */
    CHECK(fast_playback_step_state(&st, 25, GAME_SEM0_PLAYBACK, &speed, &disp, 0) == 0,
          "subsequent frame is idempotent");

    /* Playback mode, hide_scene = 1: waits until frame 18, then hides & restores. */
    memset(&st, 0, sizeof st);
    st.sites_ok = 1;
    speed = 2;
    disp = 0;
    CHECK(fast_playback_step_state(&st, 17, GAME_SEM0_PLAYBACK, &speed, &disp, 1) == FP_ACT_SPEED,
          "frame 17 sets speed only");
    CHECK(speed == 4 && disp == 0 && !st.scene_hidden, "frame 17 does not hide scene");
    CHECK(fast_playback_step_state(&st, 18, GAME_SEM0_PLAYBACK, &speed, &disp, 1) == FP_ACT_HIDE,
          "frame 18 hides scene");
    CHECK(disp == FP_HIDE_DISPLAY_MODE && st.scene_hidden && st.saved_display == 0,
          "frame 18 saves and sets display_mode=3");
    CHECK(fast_playback_step_state(&st, 19, GAME_SEM0_PLAYBACK, &speed, &disp, 1) == 0,
          "frame 19 does not re-hide");
    CHECK(fast_playback_restore_scene(&st, &disp) == 1 && disp == 0 && !st.scene_hidden,
          "detach restores display_mode");
    CHECK(fast_playback_restore_scene(&st, &disp) == 0, "second restore is a no-op");
}

static const u8 *rva_ptr(const u8 *pe, size_t len, u32 rva, size_t need) {
    if (len < 0x40) return NULL;
    u32 pe_off = fp_read_u32_le(pe + 0x3c);
    if ((size_t)pe_off + 24 > len) return NULL;
    u32 nsec = pe[pe_off + 6] | ((u32)pe[pe_off + 7] << 8);
    u32 opt = pe[pe_off + 20] | ((u32)pe[pe_off + 21] << 8);
    size_t sec_off = (size_t)pe_off + 24 + opt;
    for (u32 i = 0; i < nsec; i++) {
        size_t o = sec_off + (size_t)i * 40;
        if (o + 40 > len) return NULL;
        u32 vsize = fp_read_u32_le(pe + o + 8);
        u32 vaddr = fp_read_u32_le(pe + o + 12);
        u32 rsize = fp_read_u32_le(pe + o + 16);
        u32 rptr = fp_read_u32_le(pe + o + 20);
        u32 span = vsize > rsize ? vsize : rsize;
        if (rva >= vaddr && rva < vaddr + span) {
            size_t foff = (size_t)rptr + (rva - vaddr);
            if (foff + need <= len) return pe + foff;
            return NULL;
        }
    }
    return NULL;
}

static void test_real_exe(const char *path) {
    FILE *f = fopen(path, "rb");
    CHECK(f != NULL, "open riseofnations.exe");
    if (!f) return;
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    fseek(f, 0, SEEK_SET);
    u8 *pe = (u8 *)malloc((size_t)sz);
    CHECK(pe != NULL && (long)fread(pe, 1, (size_t)sz, f) == sz, "read exe");
    fclose(f);
    if (!pe) return;

    u32 pe_off = fp_read_u32_le(pe + 0x3c);
    u32 imgbase = fp_read_u32_le(pe + pe_off + 24 + 28);
    const u8 *tc_init = rva_ptr(pe, (size_t)sz, RVA_TC_INIT_LOAD, 8);
    const u8 *tc_gft = rva_ptr(pe, (size_t)sz, RVA_TC_GET_TIMING, 48);
    const u8 *timings = rva_ptr(pe, (size_t)sz, RVA_TURN_TIMINGS, 20);
    const u8 *lr_a = rva_ptr(pe, (size_t)sz, RVA_LR_DISPLAY_A, 16);
    const u8 *lr_b = rva_ptr(pe, (size_t)sz, RVA_LR_DISPLAY_B, 16);
    CHECK(tc_init && tc_gft && timings && lr_a && lr_b, "all RVAs map into PE sections");

    if (tc_init && tc_gft && timings && lr_a && lr_b) {
        CHECK(fast_playback_verify_bytes(imgbase, tc_init, tc_gft, timings, NULL, NULL, 0) == 1,
              "real exe passes speed-only site check");
        CHECK(fast_playback_verify_bytes(imgbase, tc_init, tc_gft, timings, lr_a, lr_b, 1) == 1,
              "real exe passes speed+scene site check");

        /* Negative mutation tests: flipping 1 byte at each site must reject. */
        u8 bad_init[8], bad_gft[48], bad_tim[20], bad_a[16], bad_b[16];
        memcpy(bad_init, tc_init, sizeof bad_init);
        bad_init[0] ^= 1;
        CHECK(fast_playback_verify_bytes(imgbase, bad_init, tc_gft, timings, lr_a, lr_b, 1) == 0,
              "mutated TurnControl::init rejected");

        memcpy(bad_gft, tc_gft, sizeof bad_gft);
        bad_gft[36] ^= 1;
        CHECK(fast_playback_verify_bytes(imgbase, tc_init, bad_gft, timings, lr_a, lr_b, 1) == 0,
              "mutated playback_speed offset rejected");

        memcpy(bad_tim, timings, sizeof bad_tim);
        bad_tim[16] = 67;
        CHECK(fast_playback_verify_bytes(imgbase, tc_init, tc_gft, bad_tim, lr_a, lr_b, 1) == 0,
              "mutated timings[4] rejected");

        memcpy(bad_a, lr_a, sizeof bad_a);
        bad_a[7] ^= 1;
        CHECK(fast_playback_verify_bytes(imgbase, tc_init, tc_gft, timings, bad_a, lr_b, 1) == 0,
              "mutated loop_render display_mode A rejected");

        memcpy(bad_b, lr_b, sizeof bad_b);
        bad_b[7] ^= 1;
        CHECK(fast_playback_verify_bytes(imgbase, tc_init, tc_gft, timings, lr_a, bad_b, 1) == 0,
              "mutated loop_render display_mode B rejected");
    }
    free(pe);
}

int main(int argc, char **argv) {
    test_state_machine();
    if (argc > 1) {
        test_real_exe(argv[1]);
    }
    if (!failed) printf("ok\n");
    return failed;
}
