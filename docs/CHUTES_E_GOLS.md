# Chutes e gols ao longo das temporadas

Estudo do relato do qww no fórum (posts 174495 e 174590, 06 e 07/12/2026): a primeira temporada tem mais chutes e gols, e cada temporada seguinte tem menos, de 2001/02 até 2005/06, nos jogos dele e nos jogos CPU × CPU; de 2006/07 em diante melhora um pouco e fica estável. O palpite dele: os técnicos "se adaptando".

## 1. O que no jogo muda com os anos: a tabela do desempenho das táticas

[observado na desmontagem] O jogo tem uma tabela global com uma linha de 0x28 bytes por tática (`[0xde1d08] + 0`; 45 táticas no banco original). A cada partida sem humano jogada pelo motor de lances, `Tactics::record_tactic_result` (0x896290, chamada do laço do motor em 0x6ba9a0) soma à linha da tática de cada clube:

| Campo | Conteúdo |
|---|---|
| +2 | jogos (word com sinal) |
| +4, +6, +8 | vitórias, empates, derrotas |
| +0xa, +0xc | gols pró, gols contra (word com sinal) |
| +0xe | pontos (3 por vitória, 1 por empate) |
| +0x10, +0x18, +0x20 | três notas f64, para o ataque total, o ataque e a defesa |

Com p = jogos, a = gols pró, b = gols contra e c = pontos (cada um pelo menos 1), q = c/p, g = a/p e r = p/b: ataque total = r·g²·q², ataque = r·g·q³, defesa = r²·g·q². A escolha da tática da IA (`MATCH_MAN::choose_computer_tactic` 0x6e0230) dá a cada tática ((3000 − t)·5 + nota·t)·0,005, com t = min(jogos, 3000) e a nota da mentalidade do momento (no máximo 3). Com a tabela vazia, todas partem iguais; com os jogos somando, a escolha passa a seguir a nota.

A tabela começa zerada na carreira nova e vai para o save. Era o candidato natural para "os técnicos se adaptando".

## 2. A medição

`src/jogo/partidas.rs`, só com `TWEAKS_ESTUDO=1`: um gancho na entrada de `match_day_apply_match_result` (0x6b5f00) grava cada partida em `estudo_partidas.tsv` (placar da entrada em +0x47/+0x48; chutes e chutes no gol do registro de estatísticas da partida, +0x5f da entrada, em +0x127/+0x128 do mandante e +0x74c/+0x74d do visitante, como lê `refresh_match_stats_values` 0x71e750) e uma foto da tabela das táticas a cada 30 dias em `estudo_taticas.tsv`. `TWEAKS_TATICAS_FIXAS=1` faz 0x896290 voltar sem somar nada: a tabela fica a da carga (zerada). O resumo é o `resultados/resumo_partidas.py`.

Duas carreiras escondidas de 5 temporadas, Inglaterra, Itália e Espanha jogáveis, banco NORMAL, **motor de lances ligado** (`prova_tweaks.py --motor`), sem outra chave do Tweaks. Partidas de liga, por jogo:

| Temporada | Táticas aprendendo (original): gols | chutes | no gol | Tabela congelada: gols | chutes | no gol |
|---|---|---|---|---|---|---|
| 2001/02 | 2,98 | 16,5 | 9,8 | 2,99 | 16,7 | 10,0 |
| 2002/03 | 3,03 | 16,3 | 9,9 | 2,93 | 16,1 | 9,7 |
| 2003/04 | 3,01 | 16,4 | 9,9 | 2,98 | 16,2 | 9,7 |
| 2004/05 | 2,95 | 16,2 | 9,7 | 2,91 | 16,0 | 9,6 |
| 2005/06 | 2,91 | 16,0 | 9,6 | 2,89 | 15,8 | 9,5 |

Cada temporada tem umas 7.200 partidas de liga; por país (ENG, ESP, ITA) o desenho é o mesmo.

## 3. O que se conclui

- **Num mundo só de técnicos da IA, a queda é pequena:** cerca de 3% nos gols e 4% nos chutes em cinco temporadas, longe do que o qww descreve.
- **A tabela das táticas não é a causa:** com ela congelada a queda é a mesma. A pequena queda que existe acompanha a do CA dos jogadores no original (a mediana cai de 82 para 73 em quatro temporadas, [EVOLUCAO.md](EVOLUCAO.md)).
- **O que fica de fora destas carreiras:** o técnico humano (nelas, o técnico de testes está de férias e a IA dirige o time dele) e o que a IA faz contra ele. A escolha da mentalidade (`MATCH_MAN::choose_mentality` 0x6df460) parte da diferença de força entre os dois lados (antes do apito, a reputação dos clubes, +0x80): quem enfrenta um clube muito mais forte escolhe uma mentalidade mais defensiva. Um clube humano cuja reputação sobe rápido passa a enfrentar mais times fechados. Também ficam de fora o banco de dados e os patches que o qww usa.

## 4. Um defeito achado no caminho

[observado] Os gols pró e contra da tabela são words com sinal. As duas táticas mais usadas passaram de 21.000 jogos em cinco temporadas, e os gols pró delas estouraram 32.767 e viraram negativos (−32.764 e −32.602 na foto de 2006-176). Com isso, as três notas dessas duas táticas caem para 0,0001 (pela regra do "pelo menos 1"), e a IA deixa de escolhê-las pela nota. Os jogos também são um word com sinal e estouram mais tarde (32.767 jogos), quando t fica negativo e a conta da escolha perde o sentido. Isso pode ter relação com a mudança que o qww vê a partir de 2006/07, mas não foi medido.
