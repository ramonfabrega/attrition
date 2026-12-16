/* RON_FAST_PLAYBACK (Lab A — opt-in fast `.rcx` playback capture):
 *
 * Why `.rcx` replay takes have been pinned at 13.8-14.1 fps (~29 min per 24k
 * Huge game): `TurnControl::do_frame_solo@009556a0` dispatches playback runs
 * (`(Game::semaphore.ptr[0] & 0x10) != 0`) to
 * `TurnControl::check_new_frame_playback@00956010`, which never checks
 * `Game::fast_forward_frame` (`!ffwd`). Instead it always paces every frame to
 * `TurnControl::timings[TurnControl::playback_speed]`, initialised in
 * `TurnControl::init@00957e20` to `game_speed` (2 = Normal = 67 ms/frame =
 * 14.93 fps ceiling).
 *
 * The engine's own `TurnControl::timings` table at VA 0x00afc4a4 holds
 * `{200, 125, 67, 50, 1}` ms/frame; speed 4 (Very Fast, the in-game `>>`
 * replay speed button) is 1 ms/frame (1000 fps ceiling) and also causes
 * `Game::loop@00591570` (`TurnControl::get_frame_timing@00957920`) to skip up
 * to 11 of 12 `Game::loop_render` calls automatically. `playback_speed` is
 * read only by `check_new_frame_playback`, `get_frame_timing`, `ReplayWin`,
 * and `TurnControl::log_data` — never by sim, AI, RNG, or checksum logic.
 *
 * Optional second arm (`-DRON_FAST_PLAYBACK_NO_SCENE`): after frame 18, also
 * sets `Scene::display_mode` (`scene[0x218]`) to 3 during playback so the
 * remaining 1-in-12 `Game::loop_render` calls skip both `Scene::render`
 * branches while keeping `loop_render`'s service work intact (proven
 * bit-identical over frames 18-34 in docs/lab/2026-09-09-live-oracle-unlocks.md),
 * and restores the saved mode on detach.
 *
 * Both actions are gated on verified instruction bytes in the loaded image and
 * on `(game[0x820] & 0x10) != 0` (playback mode only). Default builds without
 * `-DRON_FAST_PLAYBACK` do not include this file. */

#ifndef RON_FAST_PLAYBACK_H
#define RON_FAST_PLAYBACK_H

#define RVA_GAME_PTR 0x8061ecu         /* VA 0x00c061ec: GameAccess::game */
#define RVA_TURN_CONTROL_PTR 0x806180u /* VA 0x00c06180: GameAccess::turn_control */
#define RVA_SCENE_PTR 0x80620cu        /* VA 0x00c0620c: MiscAccess::scene */
#define RVA_TURN_TIMINGS 0x6fc4a4u     /* VA 0x00afc4a4: TurnControl::timings[5] */

#define RVA_TC_INIT_LOAD 0x557e25u     /* TurnControl::init: mov ebx, [turn_control] */
#define RVA_TC_GET_TIMING 0x557920u    /* TurnControl::get_frame_timing entry */
#define RVA_LR_DISPLAY_A 0x191a19u     /* Game::loop_render: first display_mode load */
#define RVA_LR_DISPLAY_B 0x191a45u     /* Game::loop_render: second display_mode load */

#define GAME_SEM0_OFF 0x820u           /* Game::semaphore.ptr[0] */
#define GAME_SEM0_PLAYBACK 0x10u       /* playback mode flag */
#define TC_PLAYBACK_SPEED_OFF 0x34u    /* TurnControl::playback_speed */
#define SCENE_DISPLAY_MODE_OFF 0x218u  /* Scene::display_mode */

#define FP_VERY_FAST_SPEED 4u          /* timings[4] == 1 ms/frame */
#define FP_HIDE_START_FRAME 18
#define FP_HIDE_DISPLAY_MODE 3u

enum {
    FP_ACT_SPEED = 1u,
    FP_ACT_HIDE = 2u,
};

typedef struct {
    int sites_ok;
    u32 speed_sets;
    u32 last_speed_before;
    int scene_hidden;
    u8 saved_display;
} FastPlaybackState;

static u32 fp_read_u32_le(const u8 *p) {
    return (u32)p[0] | ((u32)p[1] << 8) | ((u32)p[2] << 16) | ((u32)p[3] << 24);
}

/* Verify the exact instruction and table bytes before touching any live state.
 * Works both in-process against `g_base` and in host unit tests against sliced
 * buffers from `riseofnations.exe`. */
static int fast_playback_verify_bytes(u32 image_base,
                                      const u8 *tc_init_load,
                                      const u8 *tc_get_timing,
                                      const u8 *timings_bytes,
                                      const u8 *lr_display_a,
                                      const u8 *lr_display_b,
                                      int check_scene) {
    u32 va_tc = image_base + RVA_TURN_CONTROL_PTR;
    u32 va_game = image_base + RVA_GAME_PTR;
    u32 va_scene = image_base + RVA_SCENE_PTR;
    u32 va_timings = image_base + RVA_TURN_TIMINGS;

    /* TurnControl::init + 5: 8b 1d <va_tc> (mov ebx, [turn_control]) */
    if (tc_init_load[0] != 0x8bu || tc_init_load[1] != 0x1du ||
        fp_read_u32_le(tc_init_load + 2) != va_tc) {
        return 0;
    }

    /* TurnControl::get_frame_timing:
     *   +0:  a1 <va_game>              mov eax, [GameAccess::game]
     *   +5:  f6 80 20 08 00 00 10      test byte ptr [eax+0x820], 0x10
     *   +34: 8b 41 34                  mov eax, [ecx+0x34]
     *   +37: 8b 04 85 <va_timings>     mov eax, [timings + eax*4] */
    if (tc_get_timing[0] != 0xa1u || fp_read_u32_le(tc_get_timing + 1) != va_game) {
        return 0;
    }
    if (tc_get_timing[5] != 0xf6u || tc_get_timing[6] != 0x80u ||
        fp_read_u32_le(tc_get_timing + 7) != GAME_SEM0_OFF ||
        tc_get_timing[11] != GAME_SEM0_PLAYBACK) {
        return 0;
    }
    if (tc_get_timing[34] != 0x8bu || tc_get_timing[35] != 0x41u ||
        tc_get_timing[36] != TC_PLAYBACK_SPEED_OFF) {
        return 0;
    }
    if (tc_get_timing[37] != 0x8bu || tc_get_timing[38] != 0x04u ||
        tc_get_timing[39] != 0x85u || fp_read_u32_le(tc_get_timing + 40) != va_timings) {
        return 0;
    }

    /* TurnControl::timings[2] == 67 ms (Normal) and timings[4] == 1 ms (Very Fast). */
    if (fp_read_u32_le(timings_bytes + 8) != 67u ||
        fp_read_u32_le(timings_bytes + 16) != 1u) {
        return 0;
    }

    if (check_scene) {
        if (!lr_display_a || !lr_display_b) return 0;
        /* RVA 0x191a19: a1 <va_scene> 8a 98 18 02 00 00 */
        if (lr_display_a[0] != 0xa1u || fp_read_u32_le(lr_display_a + 1) != va_scene ||
            lr_display_a[5] != 0x8au || lr_display_a[6] != 0x98u ||
            fp_read_u32_le(lr_display_a + 7) != SCENE_DISPLAY_MODE_OFF) {
            return 0;
        }
        /* RVA 0x191a45: a1 <va_scene> 8a 80 18 02 00 00 */
        if (lr_display_b[0] != 0xa1u || fp_read_u32_le(lr_display_b + 1) != va_scene ||
            lr_display_b[5] != 0x8au || lr_display_b[6] != 0x80u ||
            fp_read_u32_le(lr_display_b + 7) != SCENE_DISPLAY_MODE_OFF) {
            return 0;
        }
    }
    return 1;
}

/* Pure per-frame step used by both the DLL and host unit tests. Returns a
 * bitmask of FP_ACT_* actions performed on this frame. */
static u32 fast_playback_step_state(FastPlaybackState *st,
                                    i32 frame,
                                    u8 game_sem0,
                                    u32 *playback_speed,
                                    u8 *display_mode,
                                    int hide_scene) {
    u32 acted = 0;
    if (!st->sites_ok || (game_sem0 & GAME_SEM0_PLAYBACK) == 0) {
        return 0;
    }
    if (playback_speed && *playback_speed != FP_VERY_FAST_SPEED) {
        st->last_speed_before = *playback_speed;
        *playback_speed = FP_VERY_FAST_SPEED;
        st->speed_sets++;
        acted |= FP_ACT_SPEED;
    }
    if (hide_scene && !st->scene_hidden && frame >= FP_HIDE_START_FRAME && display_mode) {
        st->saved_display = *display_mode;
        *display_mode = FP_HIDE_DISPLAY_MODE;
        st->scene_hidden = 1;
        acted |= FP_ACT_HIDE;
    }
    return acted;
}

static int fast_playback_restore_scene(FastPlaybackState *st, u8 *display_mode) {
    if (!st->scene_hidden || !display_mode) return 0;
    *display_mode = st->saved_display;
    st->scene_hidden = 0;
    return 1;
}

#ifdef RON_FAST_PLAYBACK_IN_TRACER

static FastPlaybackState g_fp;

#ifdef RON_FAST_PLAYBACK_NO_SCENE
#define FP_WANT_HIDE 1
#else
#define FP_WANT_HIDE 0
#endif

static void fast_playback_attach(void) {
    const u8 *timings = (const u8 *)(g_base + RVA_TURN_TIMINGS);
    g_fp.sites_ok = fast_playback_verify_bytes(
        g_base,
        (const u8 *)(g_base + RVA_TC_INIT_LOAD),
        (const u8 *)(g_base + RVA_TC_GET_TIMING),
        timings,
        (const u8 *)(g_base + RVA_LR_DISPLAY_A),
        (const u8 *)(g_base + RVA_LR_DISPLAY_B),
        FP_WANT_HIDE);
    emit(K_INFO, I_FAST_PLAYBACK, 0, (u32)g_fp.sites_ok,
         fp_read_u32_le(timings + 8), fp_read_u32_le(timings + 16), FP_WANT_HIDE);
}

static void fast_playback_frame(i32 frame) {
    if (!g_fp.sites_ok) return;
    u8 *game = *(u8 **)(g_base + RVA_GAME_PTR);
    u8 *tc = *(u8 **)(g_base + RVA_TURN_CONTROL_PTR);
    u8 *scene = *(u8 **)(g_base + RVA_SCENE_PTR);
    if (!game) return;
    u32 acted = fast_playback_step_state(
        &g_fp,
        frame,
        game[GAME_SEM0_OFF],
        tc ? (u32 *)(tc + TC_PLAYBACK_SPEED_OFF) : (u32 *)0,
        scene ? (scene + SCENE_DISPLAY_MODE_OFF) : (u8 *)0,
        FP_WANT_HIDE);
    if (acted & FP_ACT_SPEED) {
        emit(K_INFO, I_FAST_PLAYBACK, 1, (u32)frame, g_fp.last_speed_before,
             FP_VERY_FAST_SPEED, g_fp.speed_sets);
    }
    if (acted & FP_ACT_HIDE) {
        emit(K_INFO, I_FAST_PLAYBACK, 2, (u32)frame, g_fp.saved_display,
             FP_HIDE_DISPLAY_MODE, 1);
    }
}

static void fast_playback_detach(void) {
    u8 *scene = *(u8 **)(g_base + RVA_SCENE_PTR);
    int was_hidden = g_fp.scene_hidden;
    int restored = fast_playback_restore_scene(
        &g_fp, scene ? (scene + SCENE_DISPLAY_MODE_OFF) : (u8 *)0);
    emit(K_INFO, I_FAST_PLAYBACK, 3, (u32)g_fp.sites_ok, g_fp.speed_sets,
         (u32)was_hidden, (u32)restored);
}

#endif /* RON_FAST_PLAYBACK_IN_TRACER */
#endif /* RON_FAST_PLAYBACK_H */
