# Clubs turning professional

A study of joekeeno85's forum request (post 173740, 11/25/2026): "clubs becoming professional once they hit certain triggers". Items 1 to 4 were read from the disassembly of `cm0102.exe` 3.9.68 and from the original database; the key in item 5 was measured in a career (item 6).

## 1. The field

Each club has a professional status byte at **+0x64** (the `ProfessionalStatus` of `club.dat`, which stays the same in memory and goes into the save): **1 = professional, 2 = semi-professional, 3 = amateur**. The club points to its division at +0x57; the division has its reputation at +0x69 (the same as in `club_comp.dat`, from 1 to 20).

## 2. Where the game changes the status

Only in three places, and none of them looks at the club itself (reputation, money, attendance):

1. **Season end, per league** (`0x68a980`, a league method that walks the table by each row's destination +0x37: 0 promoted, 3 relegated). Each country's file calls it with fixed rules. The 27 calls:

   | Country | What it does |
   |---|---|
   | England | Third Division: whoever doesn't go down stays professional. Conference: whoever doesn't go up becomes at least semi-professional |
   | Scotland | Second Division: whoever goes down becomes semi-professional. Third Division: whoever doesn't go up becomes semi-professional |
   | Belgium | First Division: whoever doesn't go down stays professional. Second: whoever goes down becomes semi-professional |
   | Denmark | Superliga and First Division: whoever doesn't go down stays professional. Second: whoever goes down becomes semi-professional |
   | Germany, Netherlands, France, Russia, Croatia, Turkey, Italy | one fixed division (2. Bundesliga, Eerste Divisie, National, Russian First Division, both Croatian second divisions, both Turkish second divisions, C1 and C2): whoever doesn't go down stays professional |
   | Argentina, Brazil, Sweden | the first division (and the second, in Argentina and Brazil): whoever doesn't go down stays professional |

   "Stays professional" only raises the status (from 2 or 3 to 1); "becomes semi-professional" only lowers it (from 1 to 2).

2. **On joining a league** (`0x6830b0` and `0x687430`, in `league.cpp`; `0x5961d0`): an **amateur** club that joins a loaded division becomes **semi-professional**. It never becomes professional this way.

3. Nothing else. **Spain, Portugal and the other countries without a row in the table above never change the status**, not even when a club goes all the way up to the first division.

## 3. What the status changes in the game

From the places that read +0x64 (a partial list, from the direct comparisons):

- **contracts** (`staff_contracts.cpp`, `contract_manager.cpp`): at a semi-professional club, the contract is marked part-time; amateur clubs have their own contract rules;
- **gate receipts** (0x59a860): a match between two non-professional clubs earns less;
- **scouts** (0x7bcba8): the club's target for the report's stars is halved at a non-professional club;
- **stadium** (0x59cfa0): a build costs 875 per place at a professional club (all seated), about 100 at the others;
- **regens** (0x7a6faa): at an amateur club, a regen's contract value is capped at 5,000;
- **managers** (`manager_manager.cpp`): an amateur club gets a different weight in the manager search.

## 4. What this gives in the original database

Count from `club.dat` (professional / semi / amateur):

| Division | Pro | Semi | Amateur |
|---|---:|---:|---:|
| Spanish Second Division | 16 | 4 | 2 |
| Spanish Second Division B (the 4 groups) | 7 | 8 | 65 |
| Scottish First Division | 8 | 2 | 0 |
| Scottish Second / Third Division | 3 | 15 | 2 |
| French National | 5 | 6 | 9 |
| Portuguese Second Division B (the 3 groups) | 38 | 22 | 0 |
| English Conference | 8 | 14 | 0 |

The 6 non-professional clubs of the Spanish Second Division stay that way even if they go up and win the league: Spain has no rule at all.

## 5. The keys

All keys off by default. `professional_status = original | league` (default `original`):

- **league**: when a club joins a division (at the end of 0x6830b0, at 0x683177, the point in item 2, which runs on every promotion and relegation), it becomes **professional** if the division's reputation is at least `professional_league_reputation` (suggestion: 9, which takes the top two divisions of the big leagues and leaves out Segunda B, the Conference and C2), and at least **semi-professional** if it is at least `semi_professional_league_reputation` (suggestion: 5). It only goes up.
- Only on joining: a club that is already in the division and neither goes up nor down doesn't change (the database's 6 non-professional clubs in the Spanish second division stay that way until they go up or down).
- **Club reputation** (12/11/2026), `professional_club_reputation` and `semi_professional_club_reputation` (0 to 10,000; 0 = off, the default): at each nation's season turnover, a club whose reputation (+0x80) reaches the first value turns professional, and an amateur club reaching the second becomes semi-professional, even without changing division. It only goes up. For scale: Barcelona and Juventus 10,000, an average English third-tier club 4,000.
- **Demotions** (12/11/2026), `professional_status_down = original | keep | league` (default `original`):
  - `keep`: the fixed demotions of item 2 (0x68a980 with the last argument 0) no longer apply; a club that turned professional stays so.
  - `league`: also without the original's demotions; at the season turnover, a professional club that came from a division of reputation at least `professional_league_reputation` (the previous division also comes from the league history: the club's +0x5b, written by 0x6830b0 and 0x6831a0, is rewritten with the current division every season and only holds on the day of the move) and is in a weaker one becomes semi-professional after `professional_status_grace` full seasons there (0 = at the first turnover after dropping). The seasons come from the club's own league history (`Club_History::get_league_history` 0x443380, the consecutive years in the current division): nothing new goes into the save. A save without the history `.tmp` files has no previous division and doesn't drop. A professional club that never changed division (the database's 38 in the Portuguese Segunda B) doesn't drop: the rule is for clubs that went down.
  - The order at the turnover: the demotion first, then club reputation. A famous club in a weak division stays professional.
- **The season turnover** is the end of the loop in `game_season_update_pass` (0x5d5dd4): the entry's competitions (one of 35, at 0xb63d60, one per nation; +0 points to the nation) have just started the new season, with promotions and relegations done. The rule goes through that nation's clubs (+0x53) that are in a loaded division.

## 6. Measurement

A hidden career with Spain, Scotland and Portugal playable, NORMAL database, `league` with the suggested values (9 and 5), from July 2001 to 2003-221 (two season changes), no crash or error box. With `TWEAKS_ESTUDO=1` the `tweaks.log` records every club the key changes.

- **Turned professional by the key (6):** Xerez, promoted as a semi-professional club to the Spanish first division (reputation 19); Real Madrid B, Real Unión, Talavera and Burgos, on joining the Spanish second division (12); Stenhousemuir, on joining a Scottish division of reputation 12. In the original, the five Spanish clubs would stay semi-professional forever.
- **Amateur to semi-professional (30):** 29 clubs on joining the Spanish Segunda B (8) and 1 the Portuguese Segunda B (5). The original already does this with any loaded division; with the key the result is the same.
- No club went down because of the key, and no club that stayed in the same division changed.

**The next version's keys (12/11):** `professional_club_reputation = 5000`, `semi_professional_club_reputation = 2500`, `professional_status_down = league` with `professional_status_grace = 1`, same career (ESP SCO POR, NORMAL database, up to 2003), no crash or error box.

- **By club reputation:** Burgos, Jaén, Murcia and Gimnástic (5,000 or more) turned professional at the first turnover, even in the Segunda B; at the later turnovers no other club reached the value.
- **League demotion (grace 1):** at the 2003 turnover, professional clubs relegated in 2002 from a division of reputation 9 or more, with one full season in a weaker one, became semi-professional (over three careers: Las Palmas, Numancia, Moreirense, Nacional, Vitória de Guimarães, Dunfermline, Motherwell, Académica); clubs relegated in 2003 itself stay professional one more year, and professional clubs that never changed division (Portuguese Segunda B) didn't change. Académica dropped and came straight back through club reputation (5,021): the turnover order.
- **What the measurement fixed:** the first version read the previous division from the club's +0x5b, which the game rewrites with the current division every season; no demotion happened. The previous division now also comes from the league history (the year is the season's, 2002 = 2002/03; in Portugal and Scotland the new season's entry is already there at the turnover and the count skips it).

