# Shots and goals over the seasons

Study of qww's report on the forum (posts 174495 and 174590, 12/06 and 12/07/2026): the first season has more shots and goals, and each season after it has fewer, from 2001/02 to 2005/06, in his matches and in CPU vs CPU matches; from 2006/07 on it gets slightly better and stays stable. His guess: managers "adapting".

## 1. What in the game changes over the years: the tactic results table

[observed in the disassembly] The game keeps a global table with one 0x28-byte row per tactic (`[0xde1d08] + 0`; 45 tactics in the original database). After each match with no human played by the match engine, `Tactics::record_tactic_result` (0x896290, called from the engine loop at 0x6ba9a0) adds to the row of each club's tactic:

| Field | Content |
|---|---|
| +2 | games (signed word) |
| +4, +6, +8 | wins, draws, losses |
| +0xa, +0xc | goals for, goals against (signed words) |
| +0xe | points (3 a win, 1 a draw) |
| +0x10, +0x18, +0x20 | three f64 scores, for all-out attack, attack and defence |

With p = games, a = goals for, b = goals against and c = points (each at least 1), q = c/p, g = a/p and r = p/b: all-out attack = r·g²·q², attack = r·g·q³, defence = r²·g·q². The AI's tactic choice (`MATCH_MAN::choose_computer_tactic` 0x6e0230) gives each tactic ((3000 − t)·5 + score·t)·0.005, with t = min(games, 3000) and the score of the current mentality (at most 3). With an empty table all tactics start equal; as games add up, the choice follows the score.

The table starts empty in a new career and goes into the save. It was the natural candidate for "managers adapting".

## 2. The measurement

`src/jogo/partidas.rs`, only with `TWEAKS_ESTUDO=1`: a hook at the entry of `match_day_apply_match_result` (0x6b5f00) writes each match to `estudo_partidas.tsv` (the score from the entry at +0x47/+0x48; shots and shots on target from the match statistics record, +0x5f of the entry, at +0x127/+0x128 for the home side and +0x74c/+0x74d for the away side, as `refresh_match_stats_values` 0x71e750 reads them) and a snapshot of the tactic table every 30 days to `estudo_taticas.tsv`. `TWEAKS_TATICAS_FIXAS=1` makes 0x896290 return without adding anything: the table stays as loaded (empty). The summary is `resultados/resumo_partidas.py`.

Two hidden careers of 5 seasons, England, Italy and Spain playable, NORMAL database, **match engine on** (`prova_tweaks.py --motor`), no other Tweaks option. League matches, per match:

| Season | Tactics learning (original): goals | shots | on target | Frozen table: goals | shots | on target |
|---|---|---|---|---|---|---|
| 2001/02 | 2.98 | 16.5 | 9.8 | 2.99 | 16.7 | 10.0 |
| 2002/03 | 3.03 | 16.3 | 9.9 | 2.93 | 16.1 | 9.7 |
| 2003/04 | 3.01 | 16.4 | 9.9 | 2.98 | 16.2 | 9.7 |
| 2004/05 | 2.95 | 16.2 | 9.7 | 2.91 | 16.0 | 9.6 |
| 2005/06 | 2.91 | 16.0 | 9.6 | 2.89 | 15.8 | 9.5 |

Each season has about 7,200 league matches; by country (ENG, ESP, ITA) the pattern is the same.

## 3. Conclusions

- **In a world of AI managers only, the drop is small:** about 3% in goals and 4% in shots over five seasons, far from what qww describes.
- **The tactic table is not the cause:** with it frozen the drop is the same. The small drop there is follows the original's fall in player CA (the median falls from 82 to 73 in four seasons, [EVOLUCAO.en.md](EVOLUCAO.en.md)).
- **What these careers leave out:** the human manager (in them the test manager is on holiday and the AI runs his team) and what the AI does against him. The mentality choice (`MATCH_MAN::choose_mentality` 0x6df460) starts from the difference in strength between the two sides (before kick-off, the clubs' reputation, +0x80): a side facing a much stronger club picks a more defensive mentality. A human club whose reputation rises fast meets more sides that sit back. Also left out: the database and the patches qww uses.

## 4. A defect found along the way

[observed] Goals for and against in the table are signed words. The two most used tactics passed 21,000 games in five seasons, and their goals for went past 32,767 and turned negative (−32,764 and −32,602 in the 2006-176 snapshot). Their three scores then drop to 0.0001 (by the "at least 1" rule), and the AI stops picking them by score. Games are a signed word too and overflow later (32,767 games), when t turns negative and the choice formula stops making sense. This may relate to the change qww sees from 2006/07 on, but it was not measured.
