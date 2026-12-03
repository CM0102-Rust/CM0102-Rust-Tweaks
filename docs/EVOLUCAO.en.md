# Ability development and the `free_development` key

Forum report (02/12/2026): players stay about 15 points below their PA forever, and a player in great form loses attributes "because the game has to make space for another player to develop".

The report is right. This document shows the original routine, the measurements and what the key does.

## 1. The original routine

Development lives inside `game_daily_staff_update` (0x5ce2d0). For each player it runs three times a year: on his day (id mod 365), 120 days later and 240 days later.

1. **Each player's step** (0x5d3d09 to 0x5d4ae0). The game builds a score from age relative to peak, form, training and coaches, plus, before the peak, a PA term (PA² × 0.000075). The score becomes an index from 0 to 12 into a fixed table of steps at 0x9cd21c: −15, −13, −11, −9, −8, −6, −4, +5, +8, +10, +12, +13, +14. The step is then adjusted by age, by the nation's reputation and by a random draw, and CA is capped at the PA (0x5d4ad2). The distance between CA and PA doesn't enter the score.
2. **The redistribution** (0x5d587a to 0x5d58de). On the session's first pass, the game copies and sorts the CA of every player (the array at `[0xae2d20]`, built at 0x5d395c). The flag `[0x9cd236]` is only cleared (0x5d3a0c), never set again, so the array stays the one from when the game was loaded. Every day some CA changed, the game sorts the player records by the new CA and then by PA (qsort with 0x5d6220) and hands them the array's values in the new order, capped at the PA.

The world's list of CA values is frozen: a player only rises if another falls. Raw development is inflationary (about +4 CA a year across the world, measured below). So a player already at his PA can't keep up and loses ground every day, as the others overtake him.

## 2. The measurements

Hidden automatic careers on 3.9.68 with England, Italy and Spain playable, MINIMUM database, no other tweaks, a July snapshot of every player (`estudo_jogadores.tsv`). "Close to the PA" is the average CA change, the next year, for players aged 24 to 29 who are within 5 of their PA.

| Mode | Close to the PA | From distance 15 to 19 | World average CA, 2001 → 2004 | At the PA, aged 24–29 (2004) | Youngster aged 18 to 21 |
|---|---|---|---|---|---|
| Original (`original`) | −19.0 (98% fall) | −2.7 | 76.6 → 74.9 | 0% | +10.2 |
| No redistribution (`free`) | 0.0 | +4.6 | 76.7 → 89.0 (92.1 in 2005) | 52% (57% in 2005) | +24.1 |
| 25% blend (dropped) | −15.5 | −1.4 | 76.7 → 74.9 | 0% | +9.3 |
| 50% blend (dropped) | −11.8 | −0.9 | 76.7 → 76.1 | 0% | +11.9 |
| Taken only from those who rose (dropped) | 0.0 | +1.5 | 76.6 → 73.5 | 10% | +4.6 |
| **Balanced (`balanced`)** | **−1.2** | +2.7 | 76.6 → 75.7 (78.1 in 2005) | 10% (31% within 5) | +14.1 |

In an older ten-season career without the DLL (2001 to 2011, the same leagues), the original gives −13.6 close to the PA, and the CA of players aged 24 to 29 settles 15–20 below the PA. Of 11,118 players with a PA of at least 120, only 94 reached their PA in any snapshot between the ages of 24 and 29.

A percentage blend (the final CA between the redistributed value and the raw one) doesn't work: it runs every day for everyone, and within a few weeks it becomes the full redistribution. Taking the surplus only from those who rose fixes the players at their PA but holds back the youngsters, since those who rise are almost always young. Balanced takes it from everyone equally: players at their PA lose little, youngsters grow a bit more than in the original and the world's average CA stays stable. The middle of the list drops a little (median CA from 82 to 73 in four years), because the ordinary player who doesn't develop also pays his share.

## 3. The key

`free_development` in tweaks.cfg (default `original`):

- `original`: the game as it is.
- `free`: no redistribution (the `je` at 0x5d5880 becomes a `jmp`). Each player keeps what his own development gives, still capped at the PA. The world gets stronger over time: average CA rises about 4 a year, and half of the players aged 24 to 29 reach their PA within three seasons.
- `balanced`: a stub at 0x5d587a replaces the redistribution. Each player keeps his own development, and the world's total stays the original's (the sum of the array from the start of the session). The surplus is taken from everyone equally: one point at a time, from a random player. Players below CA 10 are left out, because taking points from them hangs the game; it was seen in one career, on 2001-278.
