# Item 5605 (`docs/CLIENT_INPUT.md` §140): run1164's lobby, four of slot 0's Citizens ordered into the capital `0/2000`
# and four more queued in it, then the game held on the packet's frame so `poolshot.py <run> 1200 --map 7` photographs
# the selected panel's queue and the garrison's window. A paused take runs to its --timeout, as run2925's.
# The bar is closed by `--bindkey OPTION_TOGGLE_IFACE_MAIN=124`. At 4528 (run2937) the same orders lose the game to the computer on 4523.
700 @garrison 0 2000 0 1 2 6 7
1180 select 2000 who=0
1185 @queueup 0 50 4 2000
1190 @key 124
1200 pause 1
1204 !quit
