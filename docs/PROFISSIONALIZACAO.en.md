# Clubs turning professional

A study of joekeeno85's forum request (post 173740, 11/25/2026): "clubs becoming professional once they hit certain triggers". Everything here was read from the disassembly of `cm0102.exe` 3.9.68 and from the original database; nothing has been measured in a career yet.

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

## 5. Proposed key (not implemented)

`professional_status = original | league` (off by default, `original`):

- **league**: when a club joins a division (the point in item 2, which runs on every promotion and relegation), it becomes **professional** if the division's reputation is at least `professional_league_reputation` (suggestion: 9, which takes the top two divisions of the big leagues and leaves out Segunda B, the Conference and C2), and at least **semi-professional** if it is at least `semi_professional_league_reputation` (suggestion: 5). It only goes up; the original's demotion rules stay.
- A trigger from the club itself, if that's what was asked: becoming professional when the club's reputation (+0x80) passes a value, even without promotion. Left for after the first version.

Measurement before releasing: a hidden career with Spain, Scotland and Portugal, counting at each season end how many clubs of each division are in each status, original against `league`.
