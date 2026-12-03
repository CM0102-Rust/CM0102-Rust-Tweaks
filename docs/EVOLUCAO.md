# A evolução do CA e a chave `free_development`

Relato do fórum (02/12/2026): os jogadores ficam para sempre uns 15 pontos abaixo do PA, e um jogador em ótima fase perde atributos "porque o jogo precisa abrir espaço para outro evoluir".

O relato tem razão. Este documento mostra a rotina do original, as medições e o que a chave faz.

## 1. A rotina do original

A evolução fica dentro de `game_daily_staff_update` (0x5ce2d0). Para cada jogador ela roda três vezes por ano: no dia dele (id mod 365), 120 dias depois e 240 dias depois.

1. **O passo de cada jogador** (0x5d3d09 a 0x5d4ae0). O jogo junta numa nota a idade em relação ao auge, a forma, o treino e os técnicos, e, antes do auge, um termo do PA (PA² × 0,000075). A nota vira um índice de 0 a 12 numa tabela fixa de passos em 0x9cd21c: −15, −13, −11, −9, −8, −6, −4, +5, +8, +10, +12, +13, +14. Depois o passo é ajustado pela idade, pela reputação da nação e por um sorteio, e o CA é cortado no PA (0x5d4ad2). A distância entre o CA e o PA não entra na nota.
2. **A redistribuição** (0x5d587a a 0x5d58de). Na primeira passagem da sessão, o jogo copia e ordena o CA de todos os jogadores (o vetor em `[0xae2d20]`, montado em 0x5d395c). A chave `[0x9cd236]` só é zerada (0x5d3a0c), nunca religada, então o vetor fica o da hora em que o jogo foi carregado. Todo dia em que algum CA mudou, o jogo ordena as fichas pelo CA novo e depois pelo PA (qsort com 0x5d6220) e devolve a elas os valores do vetor, na nova ordem, cortando no PA.

A lista de valores de CA do mundo fica congelada: um jogador só sobe se outro descer. A evolução bruta é inflacionária (uns +4 de CA por ano no mundo, medido abaixo). Por isso quem já está no PA não acompanha e perde posição todo dia, já que os outros passam à frente dele.

## 2. As medições

Carreiras automáticas escondidas no 3.9.68 com Inglaterra, Itália e Espanha jogáveis, banco MINIMUM, sem outros ajustes, fotos de julho de cada jogador (`estudo_jogadores.tsv`). A coluna "perto do PA" é a variação média do CA, no ano seguinte, de quem tem 24 a 29 anos e está a menos de 5 do PA.

| Modo | Perto do PA | Da distância 15 a 19 | CA médio do mundo, 2001 → 2004 | No PA, 24–29 anos (2004) | Jovem de 18 a 21 anos |
|---|---|---|---|---|---|
| Original (`original`) | −19,0 (98% caem) | −2,7 | 76,6 → 74,9 | 0% | +10,2 |
| Sem redistribuição (`free`) | 0,0 | +4,6 | 76,7 → 89,0 (92,1 em 2005) | 52% (57% em 2005) | +24,1 |
| Mistura de 25% (descartada) | −15,5 | −1,4 | 76,7 → 74,9 | 0% | +9,3 |
| Mistura de 50% (descartada) | −11,8 | −0,9 | 76,7 → 76,1 | 0% | +11,9 |
| Tirando só de quem sobe (descartada) | 0,0 | +1,5 | 76,6 → 73,5 | 10% | +4,6 |
| **Equilibrada (`balanced`)** | **−1,2** | +2,7 | 76,6 → 75,7 (78,1 em 2005) | 10% (31% a menos de 5) | +14,1 |

Numa carreira antiga de dez temporadas sem a DLL (2001 a 2011, as mesmas ligas), o original dá −13,6 perto do PA, e o CA dos jogadores de 24 a 29 anos se acomoda a 15–20 do PA. De 11.118 jogadores com PA de pelo menos 120, só 94 chegaram ao PA em alguma foto entre os 24 e os 29 anos.

A mistura em porcentagem (o CA final entre o valor redistribuído e o bruto) não resolve: roda todo dia, para todos, e em poucas semanas vira a redistribuição inteira. Tirar a sobra só de quem sobe acerta quem está no PA, mas segura os jovens, porque quem sobe é quase sempre jovem. A equilibrada tira de todos por igual: quem está no PA perde pouco, o jovem cresce um pouco mais que no original e o CA médio do mundo fica estável. O meio da lista desce um pouco (a mediana do CA vai de 82 a 73 em quatro anos), porque o jogador comum que não evolui também paga a parte dele.

## 3. A chave

`free_development` no tweaks.cfg (padrão `original`):

- `original`: o jogo como é.
- `free`: sem a redistribuição (o `je` de 0x5d5880 vira `jmp`). Cada jogador fica com o que a própria evolução der, ainda cortado no PA. O mundo fica mais forte com o tempo: o CA médio sobe uns 4 por ano, e metade dos jogadores de 24 a 29 anos chega ao PA em três temporadas.
- `balanced`: um trecho em 0x5d587a substitui a redistribuição. Cada um fica com a própria evolução, e o total do mundo continua o do original (a soma do vetor do começo da sessão). O que sobra sai de todos por igual: um ponto de cada vez, de um jogador sorteado. Quem tem CA abaixo de 10 fica de fora, porque tirar ponto deles trava o jogo; foi visto numa carreira, em 2001-278.
