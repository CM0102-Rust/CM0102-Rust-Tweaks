# Testes e resultados

*English version: [TESTES.en.md](TESTES.en.md)*

Tudo o que foi rodado para provar o CM0102-Rust-Tweaks, de 01/11 a 02/11/2026 (as carreiras longas de cinco temporadas em 02/11), com os números de cada execução. É a base para a postagem no fórum. **[medido]** = saiu do `tweaks.log` da execução; **[inferência]** = conclusão a partir dos números, a confirmar.

## 1. Resumo

| Frente | Situação |
|---|---|
| A DLL abre, liga as partes e respeita o exe | ✅ no 3.9.68 original, no exe com o Regen Tweak e no CLZ (NickPatcher + NickDLL) |
| Save acima de 2 GB | ✅ ligado carrega; desligado para no erro do jogo, nos dois exes |
| CLZ com `override_exe_changes = 1` | ✅ estável: seis execuções seguidas, duas delas de quase duas temporadas |
| O retrato do exe e o aviso de dependência | ✅ reconhece o original, o Regen Tweak e o CLZ; acha os desvios da NickDLL e da LaMOHatesCD em tempo de execução |
| As caixas de mensagem no log | ✅ três erros reais apanhados |
| A distribuição dos regens | ✅ em cinco temporadas, com 10 ligas (6 jogáveis e 4 de fundo), no banco de fábrica e no CLZ (§4.3) |
| A linha `ARSE` do `player_setup.cfg` | ✅ reconhecida na carreira nova e no save carregado; o `season_cap` deixa de contar pelo bit (§3.10) |
| Jogadores cinzentos (`grey_players`) | ✅ no 3.9.68 (três carreiras até 14/09/2001) e no CLZ 6.1 com a NickDLL (um mês de jogo): nenhum CA negativo, nenhum clube abaixo do original, sem queda (§3.9) |
| Nomes dos regens (`regen_names`) | ✅ no update de 2026 e no CLZ 6.1: as nações com 20 a 100 nomes passam a usar 100% os próprios; o defeito do grupo 0 sumiu (§4.7) |
| Estabilidade nas carreiras longas | ✅ cinco carreiras de cinco temporadas, sem nenhuma queda, travamento ou caixa de erro |

## 2. O método

- **A carreira automática de férias** que o próprio jogo tem (`auto_setup.cfg` com `ON_HOLIDAY=YES`): o jogo cria a carreira e o técnico humano sai de férias, sem clique nenhum. Banco `MINIMUM`, ligas jogáveis Inglaterra, Brasil e Itália, motor de partidas desligado, lances da IA ligados.
- O jogo roda **oculto**, em janela de 960×540, com a nossa `ddraw.dll` de trabalho encadeada atrás (`ddraw_chain.dll`) só pelo vídeo, sem nenhuma rotina dela trocada.
- **`log = 1`** no `tweaks.cfg`: uma linha por evento (`regen`, `birth`, `idle`, `tick` a cada mês, `crash`, `hang`, `msgbox`, `exe`, `runtime`).
- **Um jogo por pasta**, com a vigia de memória do laboratório (não roda com menos de 4 GB livres). O jogo só aceita uma cópia aberta (o mutex "Championship Manager 2001/02 Process"); nas carreiras longas, cada pasta roda com `TWEAKS_MUTEX` = um caractere próprio, uma variável de ambiente só dos testes que troca a última letra do nome do mutex, e até três carreiras rodaram ao mesmo tempo. Sem a variável, nada muda.
- **A linha `season`** (desde 02/11): em julho de cada ano, o retrato da população, só lendo a memória: jogadores e quantos estão sem clube, os elencos (mínimo, média e máximo nos clubes das competições que rodam), os regens (quantos, quantos sem clube, o máximo num clube só, e qual), os de PA ≥ 150 (quantos, sem clube, em clube grande e a reputação média do clube). `tools/logs/temporadas.py` monta a tabela por temporada.
- **Os exes:**
  - `cm0102.exe` 3.9.68 intacto (só para o retrato: ele pede o CD);
  - `cm0102-1080.exe`, o 3.9.68 com a resolução 1920×1080 do projeto CM0102: as carreiras "originais";
  - `cm0102-1080-regentweak.exe`: o mesmo com o Regen Tweak de xeno/Saturn aplicado;
  - o exe do **CLZ** (NickPatcher, NickDLL e LaMOHatesCD, banco de 2025), um nome de exe novo por execução (a marca `RUNASADMIN` que a NickDLL grava no registro).
- **Os bancos:** o de fábrica do 3.9.68; o oficial de outubro de 2026 da equipe de atualização (champman0102.co.uk), sem patch; o do CLZ.

## 3. Estabilidade

### 3.1 Exe já modificado: o Regen Tweak

O exe com o Regen Tweak muda o corpo da disputa (o elenco 45 em 0x7ad1bd). **[medido]**
- `override_exe_changes = 0`: a parte da disputa fica com a rotina do exe e o log diz "keeping the exe's own routine"; as outras ligam.
- `override_exe_changes = 1`: a disputa passa à regra nova ("overriding it").
- Nos dois casos o jogo segue normalmente.

### 3.2 CLZ

| Execução | Ajustes | Até | Resultado |
|---|---|---|---|
| clz0, clz0b, clz0c | override 0 | 2025-338 | ✅ sem falha (versões anteriores da DLL) |
| clz1 | override 1 | 2025-260 | ❌ violação de acesso; DLL antiga, sem o registro de quedas, e o Windows não guardou o local |
| clz1b | override 1 | 2026-001 | ✅ |
| clzA | override 1 | 2026-033 | ❌ data parada até o limite de 15 min; antes do vigia de travamento, sem pilha |
| clzB, clzC | override 1 | 2026-082, 2026-077 | ✅ |
| **clzLonga** | override 1 | **2027-185** | ✅ quase duas temporadas; 287 regens, 746 nascimentos |
| clzRef1, clzRef2 | nenhum ajuste (referência) | 2026-093 | ✅ |
| clzD, clzE, clzF | override 1 | 2026-092, 2026-092, 2026-077 | ✅ |
| **clzLonga2** | override 1, com o vigia, o registro de quedas e as caixas | **2027-187** | ✅ 302 regens, 750 nascimentos, nenhuma caixa de erro |

**Conclusão:** depois das duas falhas, seis execuções seguidas sem falha, duas de quase duas temporadas. As falhas foram em versões anteriores da DLL; se voltarem, o log de hoje diz onde. [medido / inferência]

**Inativos no CLZ:** zero aposentadorias pela regra nova em todas as execuções. Não é defeito: o NickPatcher do CLZ pula, na busca de aposentadorias (0x7a5790), quem tem menos de 34 anos (RetirePatchV4, salto em 0x7a5806), e quase ninguém chega à regra. O log avisa. [medido]

### 3.3 Save acima de 2 GB

Saves de teste com os itens além dos 2 GB: o do banco de fábrica com 2,55 GB (187 itens além de 2 GB) e o do CLZ (76 itens além). **[medido]**

| Exe | `save_over_2gb = 1` | `save_over_2gb = 0` |
|---|---|---|
| 3.9.68 (1080) | carrega: 187 itens, 66 MB descompactados | caixa do jogo: `friendly..cpp 4695` |
| CLZ | carrega: 76 itens, 77 MB | caixa do jogo: `friendly..cpp 4634` |

Uma lição de método: as primeiras cargas com a chave desligada pareciam passar, porque a data do save vem do começo do arquivo e a caixa de erro é desenhada pelo jogo, invisível para um teste oculto. Só o registro das caixas (§3.5) separou os dois casos.

### 3.4 O retrato do exe

| Exe | No disco | Na memória, depois das DLLs do exe |
|---|---|---|
| 3.9.68 intacto | "the same code and data as the original 3.9.68" | nada mudado |
| Regen Tweak | 83 de 11.314 funções e 3 de 373 blocos de dados; o Regen Tweak nomeado | nada mudado |
| CLZ | ponto de entrada na seção nova `.nick` (2 MB); 519 funções e 28 blocos; seis casos nomeados (Regen Tweak, RetirePatchV4, AlwaysRegenToNewGoodCountry, o ramo das nações fora do jogo pulado, as faixas raras de idade) | a NickDLL e a LaMOHatesCD mudam mais 1.205 trechos (10.090 bytes) |

Pelo catálogo do NickPatcher (`tools/exe/retrato_exe.py`, fora do jogo), o CLZ tem 85 patches reconhecidos. Na memória, dois desvios caem em trechos que os ajustes conferem; os dois foram lidos e são inofensivos [medido]:
- **0x540a50 → NickDLL**: a rotina do time B com a lista de pares do banco do CLZ; a disputa a usa para deixar os times B de fora, como a do exe faria.
- **0x5e8290 → LaMOHatesCD**: um filtro da caixa de mensagem (o aviso do CD); os outros erros continuam aparecendo.

### 3.5 As caixas de mensagem do jogo

Com `log = 1`, toda caixa vai para o log antes de aparecer. Casos reais apanhados [medido]:

| Caixa | Causa |
|---|---|
| `Database..cpp 7784` | carreira automática em português no banco oficial de outubro de 2026: a troca de idioma falha (0x5339a0). Em inglês (`ENG_UK`) anda |
| `friendly..cpp 4695` / `4634` | save acima de 2 GB sem `save_over_2gb` |
| "Coloque o CD" | o `cm0102.exe` 3.9.68 intacto pede o CD |
| `Cup..cpp 1187` | numa carreira de 10 temporadas com os ajustes, em 2001-331 (banco de fábrica): a `Cup::process_fixture` (0x51a150) não achou o mandante do jogo na chave da copa (`find_tree_slot_for_fixture` devolveu -1). Código em que a DLL não mexe; a mesma configuração, repetida, passou e chegou a 2011 |
| `match_eng..cpp 612` e `652` | no banco oficial de outubro de 2026: "Only %d home players" (e o visitante), um time sem jogadores suficientes para a partida. 2 de 8 carreiras curtas até janeiro de 2002; numa delas, em 2001-248, os ajustes ainda não tinham feito nada no jogo (nenhuma aposentadoria, nenhum jovem na disputa). O banco tem clube de competição que começa com 0 jogadores (a linha `season`): é do banco, não da DLL |

Desde 03/11, o registro também grava o detalhe que o jogo monta antes de algumas caixas (a linha `msgbox-detail`, o texto em 0xde1f64), como os times da partida no `match_eng`.

O desvio encadeia no da LaMOHatesCD no CLZ e não muda nada no jogo (as cargas e carreiras com ele ligado seguiram normais).

### 3.6 Sem SetupReg e sem administrador (CLZ v6.1)

Uma cópia do CLZ 2026 V6.1 (exe do V5.3, NickDLL nova do grupo, intocada), com o `Location` do registro apontando para outra instalação (a do V5.4) [medido, 02/11/2026]:
- `portable_folder = 1`: o log diz `portable folder: on (... Location is this folder: <a cópia>)`, e o jogo abre e grava na cópia;
- `clear_admin_flag = 1`: a NickDLL grava `WIN95 RUNASADMIN` para o exe da cópia e a DLL tira o `RUNASADMIN` na primeira `DirectDrawCreate`; a abertura seguinte não pede elevação. O `WIN95` fica: sem o modo Windows 95, o v6.1 não cria a carreira (com e sem esta DLL); com `__COMPAT_LAYER=WIN95 HIGHDPIAWARE`, sem elevação, a carreira é criada e salva (sugestão da equipe do CLZ);
- em janela, com a `ddraw.dll` do Windows o CLZ para em "Unable to initialise the graphics in windowed mode ... 16 bit colour" (caixa no log): o teste usa a `ddraw.dll` de trabalho como `ddraw_chain.dll`, só pelo vídeo (`CM_SEM_DESVIOS=1`).

### 3.7 Vídeo, resolução e CD

Carreiras automáticas curtas na pasta do banco de outubro de 2026 (inglês), sem a `ddraw_chain.dll` (a camada de vídeo é da própria DLL) [medido, 02/11/2026]:

| Exe | Chaves | Resultado |
|---|---|---|
| `cm0102.exe` 3.9.68 intacto (pede o CD) | `no_cd = 1`, `resolution = 1080` | "no CD: on", "resolution 1080: on", "video: window"; quadro de 1920×1080; a carreira anda até 2001-244 sem caixa; o retrato da memória: "no other DLL changed the exe's code" |
| `cm0102-portatil.exe` | `video = window` | quadro de 800×600 na janela; até 2001-232 |
| `cm0102-1080.exe` (já tem o CD e a resolução) | `no_cd = 1`, `resolution = 1080` | "this exe already has it" nos dois; só a trava das 30 linhas entra; até 2001-245 |
| CLZ (só os bytes do exe, sem rodar) | — | CD: 38 de 66 trechos como no 3.9.68 e 28 já trocados (14 das 33 checagens); resolução: 196 como no 3.9.68 e 5 já trocados (o mesmo código do NickPatcher); a entrada do `Area::init` igual. Com a regra de fazer o possível, a DLL completa o que falta; o CD fica com a `LaMOHatesCD.dll`, e a resolução com a NickDLL do 6.1 quando ela tem uma resolução escolhida ([COMPATIBILIDADE.md](COMPATIBILIDADE.md)) |

Depois da regra de fazer o possível (a lista da resolução completa o que o exe já tem; o CD checagem por checagem) [medido, 02/11 à noite]:

| Exe | Resultado |
|---|---|
| `cm0102.exe` intacto | CD: 66 trechos trocados agora; resolução: 201; a trava das 30 linhas; o vídeo em janela; até 2001-216 |
| `cm0102-1080.exe` | CD: 0 agora, 66 já no exe; resolução: 0 agora, 201 já no exe; até 2001-215 |
| cópia "misturada", como o CLZ (14 checagens do CD e 5 trechos da resolução já trocados) | CD: 38 agora, 28 já no exe; resolução: 196 agora, 5 já no exe; o jogo em 1080; até 2001-215 |
| cópia "estranha" (um trecho da resolução com bytes de outro patch) | a resolução recusa ("1 of 201 places ... another patch there; nothing was changed"); o CD e a trava entram; o jogo segue em 800×600 até 2001-215 |

As cópias de teste são geradas por `resultados/misto.py` a partir do `cm0102.exe`, numa pasta de teste, e apagadas depois.

Com a tela, pelo Lucas (04/11/2026, pasta de teste da 1.1.0: 3.9.68 de fábrica com `video = window`, `resolution = 1080`, `no_cd = 1`, `multiple_instances`, `grey_players = squad` e `regen_names = own`): carreira nova jogada em janela até 01/01/2002 e gravada, "tudo funciona", nenhuma caixa de erro no `tweaks.log`, regens no `regen_origins.csv`. Não foram conferidos item a item o Print Screen e o relatório de uma partida antiga.

### 3.8 Vários jogos abertos (`multiple_instances`)

Duas pastas do 3.9.68 de fábrica (as bancadas `jogo_tweaks` e `jogo_tweaks2`), os dois jogos abertos com 12 s de diferença, ocultos e em janela, e outro jogo de outra sessão já aberto na máquina [medido, 03/11/2026]. Critério: o jogo chegou ao vídeo (a linha `check:` que a DLL escreve no `DirectDrawCreate`); o recusado para antes, na caixa "Already Running" do próprio jogo (0x68d3ba), que espera um clique.

| `multiple_instances` | 1ª pasta | 2ª pasta |
|---|---|---|
| 1 | abriu (trava "...2001/02 6f59faf") | abriu (trava "...2001/02 1aa4427") |
| 0 | abriu | recusada ("Already Running") |

### 3.9 Jogadores cinzentos (`grey_players`)

Os cinzentos são os jogadores virtuais que o jogo põe antes de cada partida para completar um elenco curto (`VIRTUAL_STAFF`). A regra nova dá a eles o nível do clube ± 5 (`grey_players = squad`, `grey_players_spread = 10`). O estudo e o código são da sessão dos cinzentos do projeto CM0102 (pedido P9). Critério: a carreira chega à data sem queda nem caixa de erro, nenhum cinzento sai com CA negativo, e nenhum clube recebe cinzentos mais fracos que no original. Com `log = 1`, a DLL escreve uma linha `grey` por cinzento: o clube, a reputação, a fonte do nível (elenco ou reputação), o nível, o CA original e o novo.

**No 3.9.68** [medido pela sessão dos cinzentos, 03/11/2026]: carreira de férias oculta, banco mínimo, Inglaterra carregada, de 2001 até 14/09/2001, no `cm0102-1080.exe`. Três execuções, todas até a data.

| Execução | Regra | Cinzentos | CA original (média; negativos) | CA novo (média; mín.–máx.) |
|---|---|---|---|---|
| 1 | elenco, ou reputação sem elenco; faixa só para baixo | 149.239 | −11,7; 94.676 (63%) | 65,7; 1–171 |
| 2 | maior entre elenco e reputação; faixa para baixo | 150.449 | −12,4; 96.381 (64%) | 67,1; 10–180 |
| 3 (a publicada) | maior entre elenco e reputação; faixa centrada | 150.574 | −12,0; 95.610 (63%) | 72,3; 15–185 |

Na execução 1, 73 clubes ficavam abaixo do original: os grandes de ligas não carregadas, que no banco mínimo têm poucos jogadores reais. Na 3, nenhum dos 1.217 clubes fica mais de 1 ponto abaixo. Exemplos:

| Clube | Reputação | Nível | CA original | CA novo |
|---|---|---|---|---|
| Rochdale | 3000 | 82 (elenco) | −82 | 85 |
| Mansfield Town | 2500 | 95 (elenco) | −95 | 94 |
| Wimbledon | 5000 | 107 (elenco) | 1 | 107 |
| Corinthians | 9000 | 164 (reputação) | 143 | 164 |
| Tonga (seleção) | 500 | 45 (reputação) | −124 | 44 |

**No CLZ 6.1, com a NickDLL** [medido, 03/11/2026]: as assinaturas da parte batem no exe do CLZ 6.1 em disco e na memória (a linha "grey players: squad" no log). O teste usou o save `MenosBelgica` carregado, de férias, oculto e em janela.

| Execução | Datas do jogo | Cinzentos | Clubes | CA original (média; negativos) | CA novo (média; mín.–máx.) | Clubes abaixo do original |
|---|---|---|---|---|---|---|
| curta | 02/01 a 10/01/2027 | 184.742 | — | −60,5; 163.008 (88%) | 65,7; 19–185 | 0 |
| longa (20 min) | 02/01 a 02/02/2027 | 670.718 | 6.878 | −60,2; 589.255 (88%) | 67,6; 19–185 | 0 |

Nenhuma queda e nenhuma caixa de erro. No CLZ, com muitas ligas de fundo, o original é ainda pior que no 3.9.68: 88% dos cinzentos saem com CA negativo.

### 3.10 A linha `ARSE` do `player_setup.cfg`

A linha liga o bit do regen (0x40 do +0xb do registro de 79 bytes) em todas as pessoas, no fim da criação da carreira (README, "Quando a base tem a linha ARSE"). A DLL reconhece a carreira por um técnico humano (classificação +0x5f = 0) com o bit e, nela, conta o `season_cap` só pela própria lista.

[medido, 04/11/2026: base de fábrica, carreira automática de férias, `rule = new`, DLL de teste]

| Carreira | O save | O `tweaks.log` |
|---|---|---|
| Nova, sem a linha | — | nenhuma linha `arse` até 2001-215 |
| Nova, com `"ARSE" "" "" "" "" ""` no `player_setup.cfg` | gravado no primeiro dia (2001-194): as 26.781 pessoas com o bit, inclusive os 15 técnicos humanos | `arse` em todos os `tick` do jogo (2001-194, 215, 247) |
| Esse save carregado, com o `player_setup.cfg` de fábrica de volta | — | `arse` no `tick` e no `season` desde a carga, até 2001-244, sem caixa de erro |

O `tick` de 2001-194 da primeira carreira com a linha saiu antes de a criação terminar (a linha só age no fim dela): por isso a segunda carreira foi até 2001-247.

## 4. Os regens

### 4.1 Fora do jogo: o simulador

200 temporadas com os clubes reais de um save, pela regra original e pela nova. Os números estão no [README](../README.pt.md#a-calibração-simulador-testetelassav-200-temporadas): os grandes deixam de recolher os jovens comuns (Inglaterra 8000+: de 1,58 para 0,26 por temporada) e ficam com a parte deles dos craques (PA ≥ 140: 0,10 nos dois).

### 4.2 No jogo

Uma carreira de cada, da data inicial até a data da tabela. "Grandes" = clubes de reputação 7000 ou mais. **[medido]**

| Carreira | Banco | Até | Regens na disputa | Clubes | Máx. num clube | 10 clubes que mais receberam | Para os grandes | Reputação média do clube: PA < 100 / 100–129 / 130+ |
|---|---|---|---|---|---|---|---|---|
| original | fábrica | 2003-015 | 679 | 345 | 13 | 11% | 16% | 2861 / 5626 / 6440 |
| ajustes ligados | fábrica | 2003-022 | 480 | 343 | 3 | 4% | 4% | 2772 / 4507 / 5188 |
| ajustes ligados (2ª) | fábrica | 2003-027 | 466 | 334 | 3 | 5% | 5% | 2595 / 4568 / 6091 |
| original | outubro de 2026 | 2002-180 | 293 | 198 | 8 | 18% | 9% | 2968 / 5413 / 5428 |
| ajustes ligados | outubro de 2026 | 2002-180 | 152 | 122 | 2 | 13% | 3% | 3313 / 4528 / 5608 |
| ligados + `unattached = only_if_no_room` | outubro de 2026 | 2002-180 | 266 | 192 | 2 | 8% | 2% | 2929 / 4093 / 5009 |
| CLZ, regra do exe (Regen Tweak) | CLZ | 2026-093 | 59 e 68 | 40 e 46 | 6 e 4 | 46% e 41% | 2% e 1% | 4139 e 4030 / 5262 e 4929 / nenhum |
| CLZ, override 1 | CLZ | 2027-187 | 302 | 228 | 3 | 9% | 4% | 3228 / 4535 / 7130 |

O que os números mostram:
- **A concentração some.** Na regra original, um clube chega a receber 13 regens em uma temporada e meia e os grandes ficam com 16%; com os ajustes, ninguém passa de 3 (o teto de 2 por 365 dias) e os grandes ficam com 4% a 5%.
- **O jovem vai para um clube do tamanho dele.** A reputação média do clube sobe com o PA nas duas regras; com os ajustes, os jovens comuns e os médios se espalham pelos clubes médios, e os de PA alto continuam indo para clubes fortes.
- **Os jovens de 19 e 20 anos.** Com as idades da tabela, parte dos jovens nasce com mais de 18 anos e, pela regra original de quem vai à disputa, começa sem clube: daí a queda de 293 para 152 na disputa no banco de 2026. Com `unattached = only_if_no_room`, todos os 266 nascidos das nações no jogo foram à disputa (os outros 71 são de nações fora do jogo), espalhados por 192 clubes, e nenhum ficou sem clube.
- **Os inativos** (`retire_idle_players`): 35 a 37 aposentadorias nas carreiras de fábrica até 2003 e 16 nas de 2026 até meados de 2002; cada ficha liberada vira um regen semanas depois.

### 4.3 Carreiras longas: cinco temporadas, 10 ligas

Ligas jogáveis Inglaterra, Brasil, Itália, Espanha, Alemanha e França; de fundo Argentina, Portugal, Holanda e Escócia. Banco de fábrica de 2001 a 2006 e CLZ de 2025 a 2030. Os ajustes ligados com `unattached = only_if_no_room`; na fábrica com `protect_young_unemployed = 23` (de um `.cfg` anterior), no CLZ com o padrão de hoje, 0. **[medido]**

Na primeira temporada da fábrica, a carreira ligada teve bem menos regens que a original (318 contra 1.119): a proteção dos menores de 23 corta a reciclagem dos jovens sem clube em regens. Em cinco anos a diferença some (7.573 contra 7.476), e o padrão do `.cfg` passou a 0.

**Defeito achado e corrigido no caminho:** o teto de 2 jovens por clube a cada 365 dias contava só os regens que ainda estavam no elenco. O clube que emprestava, vendia ou mandava o jovem ao time B voltava a receber: na primeira carreira ligada, o Real Valladolid e o Real Madrid receberam 15 cada pela disputa em quatro anos, quase todos pela surpresa, porque na Espanha só a primeira divisão roda e a surpresa sorteia entre uns 20 clubes. Agora a DLL guarda cada jovem que entregou, com a data, e o teto conta por essa lista (ou pelo elenco, o que for maior: a lista não vai para o save). A "ligada v1" é a carreira com o defeito; a "v2", a corrigida.

**A disputa, somada nas cinco temporadas:**

| Carreira | Jovens na disputa | Clubes que receberam | Máx. num clube numa temporada | Quem mais recebeu (5 anos) | Para os grandes | PA ≥ 150 na disputa | Aposentadorias de inativos |
|---|---|---|---|---|---|---|---|
| original (fábrica) | 4.518 | 1.488 | 12 | Real Madrid, 26 | 15% | 93 | — |
| ligada v1 (teto vazando) | 6.909 | 2.162 | 8 | Real Valladolid, 20 | 8% | 165 | 775 |
| **ligada v2** | 6.955 | 2.188 | **2** | San Martín de Tucumán, 9 | 6% | 177 | 772 |
| CLZ, regras do Nick | 1.947 | 613 | 11 | River Plate, 23 | 14% | 14 | — |
| **CLZ, as nossas** (override 1) | 3.454 | 1.239 | **2** | ABC (RN), 9 | 5% | 37 | 9 |

(Um 3 numa temporada da v2 é de dois clubes diferentes com o mesmo nome, "US Montagnarde", de reputações 1000 e 540; cada um recebeu 2.)

**A população em julho do último ano** (a linha `season`):

| Carreira | Jogadores | Sem clube | Elenco médio (máx.) | Regens | Regens sem clube | Máx. de regens num clube | PA ≥ 150: total / sem clube / em clube grande |
|---|---|---|---|---|---|---|---|
| original, 2006 | 36.518 | 3.220 | 30,9 (50) | 7.476 | 899 | 47 | 230 / 12 / 42 |
| ligada v1, 2006 | 36.531 | 2.484 | 30,7 (48) | 7.490 | 372 | 18 | 223 / 1 / 66 |
| **ligada v2, 2006** | 36.574 | 2.509 | 30,6 (48) | 7.573 | 353 | 17 | 244 / 2 / 72 |
| CLZ do Nick, 2030 | 38.982 | 2.855 | 26,2 (46) | 5.258 | 233 | 27 | 165 / 2 / 18 |
| **CLZ, as nossas, 2030** | 38.989 | 2.687 | 26,0 (47) | 5.263 | 77 | 24 | 175 / 1 / 28 |

O que os números mostram:
- **O teto é exato.** Com a correção, nenhum clube recebe mais de 2 jovens por temporada pela disputa; em cinco anos, o que mais recebeu ficou com 9 (contra 26 do Real Madrid na original e 23 do River Plate na regra do Nick). Os grandes ficam com 5% a 6% (15% na original, 14% no Nick).
- **A população fica estável.** O número de jogadores e de regens é o mesmo nas duas regras, e o elenco médio também; os ajustes não fazem o mundo encolher nem inchar.
- **Menos jovens sem clube.** Com `unattached`, quase todo regen de nação no jogo vai à disputa: a disputa recebe 50% (fábrica) a 80% (CLZ) mais jovens, espalhados por 50% (fábrica) a 100% (CLZ) mais clubes, e os regens sem clube caem de 899 para 353 (fábrica) e de 233 para 77 (CLZ).
- **Os craques continuam chegando aos grandes**, agora pelo mercado: os regens de PA ≥ 150 em clubes grandes sobem de 42 para 72 (fábrica) e de 18 para 28 (CLZ), mesmo com os grandes recebendo menos na disputa.
- **O acúmulo que sobra é de nação fora do jogo.** Mesmo com o teto, um clube junta 17 regens em cinco anos na fábrica e 24 no CLZ (47 e 27 sem os ajustes). A segunda carreira do CLZ com as nossas regras, já com o nome do clube na linha `season`, mostrou quem é: o AS Douanes, de Dakar (Senegal, nação fora do jogo), com 8, 13, 16 e 17 regens de 2027 a 2030, e nenhum deles pela disputa (o clube não aparece em nenhuma linha `regen`). Nas nações fora do jogo, o regen segue o caminho original e não passa pelo teto; como esses clubes não jogam competição que roda, ninguém os contrata e os regens se juntam. Para quem joga, o efeito é invisível; um teto também ali é uma opção futura. Na primeira temporada o líder era o MC Algiers (Argélia, também fora do jogo).
- **A repetição confirma.** A segunda carreira do CLZ com as nossas regras deu o mesmo quadro da primeira: máximo de 2 por clube em cada temporada, grandes com 4% a 6%, 5.259 regens (69 sem clube) e 171 de PA ≥ 150 em 2030.
- **Inativos:** 772 aposentadorias em cinco anos na fábrica; 9 no CLZ, onde o RetirePatchV4 barra quase todas (o log avisa).
- **Estabilidade:** as cinco carreiras chegaram à data, de 1 h 23 min a 2 h 11 min cada, sem nenhuma queda, travamento ou caixa de erro.

### 4.4 Carreiras de 10 temporadas (2001 a 2011)

As mesmas 10 ligas, banco de fábrica, a original contra os ajustes como vão para o jogador (o `tweaks.cfg` de hoje, com `protect_young_unemployed = 0`, mais `unattached = only_if_no_room`). As duas chegaram a 2011-202, em 2 h 48 min e 2 h 42 min, sem queda, travamento ou caixa de erro. **[medido]**

**A disputa, somada em 10 temporadas:**

| Carreira | Jovens na disputa | Clubes que receberam | Máx. num clube numa temporada | Quem mais recebeu | Para os grandes | Sem clube | PA ≥ 150 na disputa | Aposentadorias de inativos |
|---|---|---|---|---|---|---|---|---|
| original | 12.257 | 1.894 | 14 | Real Madrid e Milan, 57 cada | 15% | 1 | 331 | — |
| ajustes | 18.932 | 2.745 | **2** | Burgos, 19 | **4%** | 84 | 587 | 2.278 |

**A população em julho, ano a ano (linha `season`):**

| Julho | Original: sem clube / elenco médio / regens sem clube / máx. num clube | Ajustes: sem clube / elenco médio / regens sem clube / máx. num clube |
|---|---|---|
| 2002 | 1.008 / 32,5 / — / 7 | 675 / 32,7 / — / 2 |
| 2004 | 1.954 / 32,9 / — / 15 | 1.512 / 32,9 / — / 8 |
| 2006 | 3.168 / 30,9 / 913 / 23 (Tigre) | 2.418 / 30,9 / 367 / 15 (U. Las Palmas) |
| 2008 | 3.544 / 29,9 / — / 34 (Defensores de Belgrano) | 2.278 / 28,9 / 607 / 23 (U. Las Palmas) |
| 2011 | 3.282 / 30,3 / 1.785 / 40 (Tigre) | 2.079 / **27,6** / 869 / 30 (U. Las Palmas) |

Em 2011: 18.875 regens na original e 18.982 com os ajustes; PA ≥ 150: 868 (42 sem clube, 245 em clube grande) contra 867 (9 sem clube, 238 em clube grande).

O que os números mostram:
- **O teto se mantém por 10 anos:** nenhum clube passa de 2 jovens por temporada pela disputa. Na original, o Real Madrid e o Milan recebem 57 cada, e um clube chega a 14 numa temporada.
- **Os grandes recebem 4% dos jovens da disputa (15% na original) e terminam com o mesmo número de craques** (238 contra 245 de PA ≥ 150 em clube grande): chegam a eles pelo mercado.
- **Muito menos talento perdido:** os regens sem clube caem pela metade (869 contra 1.785), e os de PA ≥ 150 sem clube de 42 para 9.
- **O acúmulo que sobra vem do mercado:** o Universidad de Las Palmas junta 30 regens, mas só 2 vieram pela disputa (o log mostra cada jovem da disputa e o clube); na original, o Tigre junta 40, quase todos pela disputa (30). Desde 03/11 a linha `season` separa os regens do clube líder que a disputa deu a ele (`given by the contest`) dos que passaram pela disputa rumo a outro clube e chegaram depois por transferência ou empréstimo (`via the contest to another club`); antes, o "from the contest" juntava os dois (na carreira com `outside_competitions = 0,25`, o Getafe tinha 15 "from the contest", mas a disputa só lhe deu 3).
- **Ponto a acertar: o elenco médio dos clubes das competições cai** de 32,9 (2004) para 27,6 (2011) com os ajustes; na original fica em torno de 30. O total de jogadores é igual nas duas; com os ajustes, menos jogadores livres (2.079 contra 3.282) e os jovens espalhados por 2.745 clubes, muitos fora das competições. As variantes do §4.5 descartam os inativos como causa; o teto de 3 ajuda pouco.
- **Sem clube na disputa (84):** a partir de 2007, 16 a 26 jovens por temporada não acham clube elegível no país (elencos no teto ou teto da temporada): é o `unattached` funcionando como pedido ("sem clube só sem vaga").

### 4.5 Por que o elenco cai, e o clube "depósito"

**As variantes (10 temporadas cada, o resto igual ao §4.4)** [medido]:

| Julho | Elenco médio: ajustes (§4.4) | sem os inativos | teto de 3 por temporada |
|---|---|---|---|
| 2004 | 32,9 | 32,8 | 32,9 |
| 2006 | 30,9 | 30,8 | 31,3 |
| 2008 | 28,9 | 28,9 | 29,7 |
| 2010 | 27,9 | 28,1 | 29,0 |
| 2011 | 27,6 | 27,8 | 28,7 |

- **Os inativos não são a causa:** sem eles, o elenco cai do mesmo jeito.
- **O teto de 3 segura cerca de um jogador por elenco** (28,7 contra 27,6 em 2011), com os grandes ainda em 4% a 10% da disputa. Não resolve sozinho. A causa mais provável é o espalhamento dos jovens por clubes fora das competições (2.745 clubes recebem na carreira de 10 anos). Decisão do Lucas (03/11): uma chave nova, `outside_competitions`, o peso dos clubes fora das competições (1 = como hoje; 0 = nunca); uma carreira de 10 temporadas com 0,25 está rodando.

**Um clube "depósito" de regens (resolvido em 06/11, ver o fim desta seção):** em várias carreiras com os ajustes, um clube fora das competições junta muitos regens que não vieram da disputa (a linha `season` mostra quantos vieram dela): o Universidad de Las Palmas com 30 (§4.4) e, em outras carreiras, o Guiseley (inglês, fora das ligas) com 13 a 49. Nas carreiras da original, o clube com mais regens recebeu a maior parte pela disputa (o Tigre, 30 de 40).

Uma suspeita, descartada [medido]: a lista `PELA_DISPUTA` da DLL (um `Vec` que crescia a cada jovem na linha do jogo) pareceu a causa, porque o Guiseley apareceu nas três primeiras carreiras com ela e sumiu sem ela. Mas a carreira final, com um mapa de bits fixo no lugar da lista, também teve o Guiseley (13 em julho de 2002). Contagem: o depósito do Guiseley apareceu em 4 de 8 carreiras com a DLL nova (com e sem a lista) e em 0 de 2 com a anterior; é a trajetória da carreira, que muda com qualquer diferença (o jogo sorteia pelo relógio e lê memória não inicializada), e não um defeito da lista. O mapa de bits ficou: não alocar na linha do jogo é a prática certa.

O que falta saber: se esses regens chegam por contratação ou por empréstimo (no empréstimo, o +0x39 do jogador passa a ser o clube que recebe), e se o mesmo acontece na original sem ser notado (a disputa original já concentra tanto que o depósito não aparece no topo). Para isso, um save no meio de uma carreira com o depósito, lido com `tools/regens/regens_por_clube.py`.

Uma leitura da memória do jogo em execução (de fora, só leitura; `resultados/deposito.py`), na carreira final do §4.5 em 2003: o Guiseley tinha 16 jogadores, **todos regens**, de 17 a 21 anos. O clube de fora das ligas trocou o elenco inteiro por jovens. A leitura do dono do contrato não deu valores coerentes (o leiaute do contrato ainda não está certo), então contratação contra empréstimo segue em aberto.

**E na original?** Uma temporada da original, lida da mesma forma em julho de 2002: o clube com mais regens era o SC Kleve (Alemanha), com 6 jogadores, **todos regens**, nenhum pela disputa. É o mesmo fenômeno: um clube pequeno, fora das competições, perde o elenco do banco e o refaz com jovens livres. Na original ele fica escondido atrás dos clubes que a disputa enche (o Tigre com 30 pela disputa); com os ajustes, a disputa tem teto e o depósito passa a ser o clube com mais regens. **É do jogo, não dos ajustes** [medido nesta carreira; uma só]. O Guiseley nem existe com esse nome nessa carreira da original: o conjunto de clubes muda de uma carreira para outra.

**A causa: a lista da nação, na criação dos regens da fornada (06/11)** [medido]. Não é a reputação: a do Guiseley era +1 em 2002 e −4 em 2003; a negativa vem depois. Uma leitura anterior concluiu que os regens dele foram contratados depois, pelo próprio jogo; estava errada, porque a marca de origem não cobria a criação. No fim da `regenerate_as_youth_player` (0x7abac0), o jovem que não vai à disputa vai, 1 vez em 10, para um clube da lista da nação (0x7ad590, chamada em 0x7acf4f), que só tem clubes de reputação ≤ 2: o Guiseley, o SC Kleve, o Savon Pallo. A fornada cria cerca de 3.000 regens de uma vez por essa rotina; a DLL já segurava a disputa, mas não esse caminho, e numa fornada com todas as ligas 127 jovens saíram da criação nesses clubes (18 no Guiseley). Na original é o mesmo caminho, só que com poucos regens por dia (o SC Kleve com 6 numa temporada).

Correção: na fornada, a DLL segura também a lista da nação, só para as nações da garantia, como a disputa; fora da fornada, a regra original. Resultado na mesma carreira com todas as ligas, até julho de 2003: 0 jovem com clube na criação; o clube com mais regens passou a ser o Prato (12, todos pela cota e pelas sobras da fornada), contra o Guiseley com 41; os 57 clubes de reputação negativa com 1 regen, contra 20 [medido, `resultados/sem_deposito.log`].

### 4.6 De quem é cada regen (`regen_origins`)

**A prova (03/11), na base de fábrica**, com o verificador `tools/regens/conferir_origens.py`: ele confere cada regen do `regen_origins.csv` contra um save da mesma carreira, gravado depois. O regen tem de ser regen no save, com o mesmo nome, a mesma nação e o mesmo PA, e o PA tem de ser o da ficha registrada, a do dono. Uma mutação proposital (um PA e um nome trocados no CSV) deu 3 erros: o verificador discrimina. **[medido]**

| Prova | Regens | Donos desconhecidos | Erros | Reserva na carga / na gravação |
|---|---|---|---|---|
| 1. Carreira nova, de julho a 01/12/2001, gravada | 23 | 0 | 0 | — / 0 |
| 2. Carga dela, até 30/05/2002, gravada | 550 | 0 | 0 | 0 / 0 |
| 3. Carga dela, até 29/07/2002, gravada | 265 | 0 | 0 | 0 / 511, todos com dono |
| 4. Carga da 3 **sem** o `.regens`, até 07/10/2002 | 450 | 168 | 0 | 511: 326 donos recuperados do jogo, 185 desconhecidos |
| 5. Carga da 3 **com** o `.regens`, até 07/10/2002 | 450 | 0 | 0 | 511: 511 do arquivo / 77, todos com dono |
| 6. **CLZ 6.1**: o `MenosBelgica.sav` do Lucas (sem a Bélgica), 60 dias até 03/03/2027, gravado | 745 | 0 | 0 | 0 / 318, todos com dono |
| 7. CLZ 6.1: carga da 6 com o `.regens` dela | — | — | — | 318: 318 do arquivo, 0 desconhecidos |
| 8. CLZ 6.1: o `MenosBelgica.sav` com o `.regens` da 6 ao lado, de propósito | — | — | — | o arquivo recusado ("é de outra gravação"), nenhum dono atribuído |

**O CLZ 6.1** (exe do V5.3 com NickPatcher, a NickDLL mais nova do grupo e a LaMOHatesCD, numa cópia com as pastas do pacote; `override_exe_changes = 1`, `clear_admin_flag = 1`, `portable_folder = 1`): a carreira automática do CLZ 6.1 para na criação ("human_manager.cpp 2635" ou "Setup.cpp 7441", também com o registro desligado), então a prova parte de um save do Lucas, com o técnico posto de férias depois da carga (só na DLL de teste). Abrir: o modo Windows 95, do registro ou de `__COMPAT_LAYER`, faz o `CreateProcess` pedir elevação (erro 740); com `__COMPAT_LAYER=Win95VersionLie`, num exe de nome novo (sem a marca da NickDLL), abre sem elevação, carrega e anda. Os 31 regens que mudaram de clube depois de nascer foram quase todos para o U21 ou o time B do mesmo clube.

**O `.regens` é conferido na carga** (achado ao pensar em como ele faltaria): o arquivo leva a lista das fichas da reserva na gravação, e só vale se a reserva do save carregado for idêntica. Um `.regens` velho (o save regravado com o registro desligado, ou por outra DLL, ou copiado de outro save) daria donos errados, porque o id da ficha volta a ser usado quando um regen se aposenta; agora ele é recusado (prova 8). O verificador confere só os regens nascidos antes do "saved as" do save: os do mesmo dia, depois da gravação, não estão nele.

O que essas provas corrigiram, antes do lançamento:
- **O caminho do técnico.** O jogador que se aposenta e segue como técnico põe a ficha na reserva pela 0x7a8350, cujo 1º argumento é o **índice da pessoa**, e não a ficha. A DLL tratava esse número como ficha e quase nunca achava o dono: daí os desconhecidos numa carreira nova (1 em 32, o Mark Evans, na primeira pasta de teste).
- **A carga.** Num save carregado, as fichas que já estavam na reserva perdiam o dono, e no meio do ano a reserva tem centenas delas (511 em julho). Agora, ao gravar o jogo, a DLL grava ao lado do save um `X.regens` com os donos das fichas da reserva e o lê na carga. O save não muda. Sem o arquivo, ela recupera o dono que a fila gravou na entrada, quando ele ainda aponta para a ficha (326 de 511); o resto fica "desconhecido", e a linha diz por quê.
- **O nome da carreira.** O jogo grava num `temp_save_file.sav` e renomeia no fim (o bit 0x20000000 do `game.cfg`), e o `-load` chega em minúsculas. A carreira vinha do `CreateFileA` e saía "temp_save_file.sav". Agora vem da carga e da gravação (as entradas de 0x82a9c0 e 0x82e430, desviadas com trampolim) e usa o nome como está no disco.
- **Uma linha falsa.** A 0x7abac0 desiste quando a pessoa não está aposentada ou tem clube. A DLL só registra quando a ficha da frente da reserva foi de fato para a pessoa.
- **O Excel.** O CSV sai com BOM (UTF-8): abre com dois cliques. Se o arquivo estiver aberto no Excel (trancado), as linhas esperam na memória e entram depois; se o jogo fechar antes, vão para `regen_origins_pending.txt` e entram na próxima abertura.

Como a DLL acha o dono da ficha (sem mudar nada no jogo nem no save): desvia as duas chamadas por onde a ficha de um jogador aposentado entra na reserva (a fila, 0x7a87d0 em 0x7a64c9 e 0x7a64e2, e o jogador que vira técnico, 0x7a8350 em 0x7a6335) e anota, numa tabela fixa da DLL indexada pela ficha, o nome, o id, a idade, o CA e o PA do dono **naquele momento**. Na criação (0x7abac0, chamada em 0x7a664f, a única), lê a vaga (A) antes da sobrescrita e a ficha da frente da reserva, que é a que o jogo usa sempre. A liberação do jogo (0x82ff40) zera a tabela: outra carreira começa limpa. Se qualquer um desses pontos difere do 3.9.68, o registro não liga, e o `tweaks.log` diz onde. A NickDLL do 6.1 aponta para as chamadas da carga; por isso a carga é desviada na entrada, por onde ela passa de qualquer jeito (provas 6 a 8).

Um achado no caminho: o jovem que nasce **sem clube** e com menos de 20 anos tem a reputação cortada pelo jogo (0x7acf61..0x7acf94: atual e em casa no máximo 1250, mundial 1), e fica quase invisível para a IA. O PA não é mexido em nenhum caso, e a normalização dos atributos (0x538ec0, 0x538bc0) vale para todos, com ou sem clube.

### 4.7 Os nomes dos regens (`regen_names`)

Os nomes ficam no banco (first_names.dat e second_names.dat: o nome, a nação e um peso de quão comum ele é). A regra de quando a nação usa os próprios nomes está no exe: só acima de 100; com 100 ou menos, ela pega emprestado de outra nação do grupo de língua ou da tabela do mundo inteiro.

**Os bancos** [medido nos arquivos, 03/11/2026]:

| Banco | Nações | Primeiros nomes | Sobrenomes | Pegam emprestado (original) | Ainda pegam com mínimo 20 |
|---|---|---|---|---|---|
| Original de fábrica | 213 | 44.281 | 104.395 | 125 | — |
| Update de outubro de 2026 | 231 | 61.960 | 115.831 | 100 | 15 |
| CLZ 6.1 | 231 | 54.697 | 103.186 | 108 | 15 |

As 11 nações sem nenhum nome (nos dois bancos novos) são extintas ou duplicadas: União Soviética, Iugoslávia, Zaire, Suazilândia, Antilhas Holandesas...

**No jogo** [medido, 03/11/2026]: uma DLL de teste pede 200 primeiros nomes e 200 sobrenomes a cada uma das 231 nações pelas próprias rotinas do jogo (desviadas ou não), no primeiro dia, e confere a nação de cada nome devolvido.

| Banco e regra | Primeiros nomes próprios (nações com 20 a 100) | Sobrenomes próprios (20 a 100) | Primeiro nome da tabela certa (todas) | Nações com mais de 100 |
|---|---|---|---|---|
| Update 2026, original | 234 de 16.000 (1,5%) | 352 de 16.000 (2,2%) | 44.400 de 46.200 (o grupo de língua 0 tira da tabela dos sobrenomes) | 100% próprios |
| Update 2026, `regen_names = own` | 16.000 de 16.000 | 16.000 de 16.000 | 46.200 de 46.200 | 100% próprios |
| CLZ 6.1 com a NickDLL, `own` (save carregado) | 16.800 de 16.800 | 17.000 de 17.000 | 46.200 de 46.200 | 100% próprios |

Exemplos no update 2026 (primeiros e sobrenomes próprios em 200): Serra Leoa, Bahrein, Cuba, Andorra e Liechtenstein, de 0 e 0 para 200 e 200; Vietnã, de 200 e 26 para 200 e 200; Inglaterra e Brasil, 200 e 200 nos dois. As carreiras (criada no update 2026, carregada no CLZ 6.1) seguiram sem queda nem caixa de erro.

## 5. Os empréstimos e a verba (`loans`, `budget_caps`)

Carreiras automáticas com **todas as ligas do banco**, de julho de 2001 a julho de 2003. Rodaram quatro ao mesmo tempo, em bancadas separadas, com o modo de medição (`TWEAKS_ESTUDO=1`) e as regras ligadas uma de cada vez. O resultado e o que cada parte fez estão em [EMPRESTIMOS.md](EMPRESTIMOS.md) §4. Como foi o teste:

- **Primeiro cada item sozinho, depois as combinações** (o pedido do Lucas: nunca tudo de uma vez). A base original rodou três vezes para medir o ruído: ±5% na maioria das contagens, ±0,1 a 0,3 na evolução do CA.
- **O que se mede** (o `estudo_*.tsv` de cada carreira):
  - os empréstimos e as transferências concluídas;
  - as decisões do dono;
  - os jovens promissores (até 21, PA − CA ≥ 30) e o CA deles a cada julho;
  - os jogos de liga de cada emprestado (das estatísticas da competição);
  - a verba e o gasto dos clubes.
- **As quedas:** sem o piso do elenco, três de quatro carreiras caíram:
  - "Only 10 away players" num time reserva;
  - um erro de copa;
  - uma falha de memória.

  Com `loan_squad_min = 20`, quatro de quatro chegaram a julho de 2003. As travadas de mais de 60 s em julho de 2001 acontecem também na base original com quatro jogos ao mesmo tempo: é a montagem das listas de procura do jogo.
- **Pelo `tweaks.cfg`** (sem o modo de medição): uma carreira curta com o `tweaks.cfg` do repositório e `log = 1` mostra a linha `loans: on (...)` e os contadores na linha `tick`.
- **O `tweaks.cfg` do repositório** (com `log = 1`, 14/11/2026) [medido]:
  - **Jogo de fábrica, todas as nações, até o fim de 2003:** duas carreiras com os empréstimos e uma sem, nenhuma queda. A primeira com os empréstimos parou em 2003-324 na caixa `match_eng..cpp 652` ("Only 10 away players", as reservas da Triestina); a repetição e a carreira sem os empréstimos chegaram a 2003-359 sem caixa. Uma em três: ainda não dá para dizer se vem dos empréstimos.
  - **CLZ (o save de 2026, até 2027-181):** sem queda. O dono aceitou 4.632 pedidos de empréstimo e recusou 1.075. Caixas do jogo que não param a carreira: `contract_manager..cpp 5929` em 2027-012 (duas de quatro carreiras) e "Only 10 home players" nas reservas (duas carreiras).
  - **A caixa 5929:** o `end_loan` do jogo (0x4d07e0) encerra o empréstimo de quem está sem clube. A passagem diária confere o clube antes de chamar; a transferência (0x8c9d5d) não. Com `loans = on`, a DLL faz o que a passagem diária faz: só tira o contrato de empréstimo, sem a caixa, e registra a linha `loan_end_noclub` com o jogador, o vencimento do contrato e o fim do empréstimo. A causa ainda não está achada: o empréstimo passando do contrato não é (184 empréstimos assinados no CLZ, nenhum além do contrato).
  - **A mensagem da fornada no CLZ:** com `intake_news = 1`, o jogo do CLZ caía ao carregar o save (0x782c30, em `NewsItem::get_action_button`). O CLZ muda, depois que a DLL carrega, as duas rotinas de notícia que a mensagem desvia (0x77bc80 e 0x782b70). Agora a DLL confere as duas na abertura: se outra DLL mudou alguma, desfaz os dois desvios e desliga a mensagem, com uma linha no registro; a fornada segue. No CLZ, sem queda; no jogo de fábrica, a mensagem continua ligada.
- **10 temporadas, as 10 ligas do §4.4** (jogo de fábrica, 14/11): sem queda, sem caixa do jogo e sem `loan_end_noclub` até 2010-214, onde acabou o limite de 5 horas. Os jogadores ficaram em 86,6 a 86,7 mil por temporada (50,4 a 51,7 mil sem clube). Uns 33 minutos por temporada, contra uns 16 no §4.4: o registro teve 26 milhões de linhas `grey` (1,4 GB) e a máquina estava dividida com outras sessões; a 1.4 não foi repetida nas mesmas condições.
- **Falta:** uma carreira com clube humano.

## 6. Os cinzentos: o apelido e a efetivação (`grey_players_names`, `grey_signing`)

- **O apelido, numa carreira escondida** (3.9.68, banco mínimo, Inglaterra, Brasil e Itália jogáveis, até 2001-244, 17/11/2026) [medido na memória]:
  - os 16 cinzentos de clubes brasileiros criados por último saíram com apelido, todos diferentes, e com nome e sobrenome de uma palavra;
  - exemplos: no Flamengo, Duda, Formiga, Anselmo e Romero; no Atlético-PR, Lalo, Gilberto e Cruz;
  - sem queda nem caixa de erro.
- **O apelido no CLZ** (o jogo do Lucas, 17/11): todos os cinzentos do Friburguense passaram a aparecer com apelido.
- **A efetivação, gravada e carregada** (CLZ v6 com a NickDLL de 15/11 e a CLZ.DLL, 17/11): o Lucas efetivou um cinzento do time principal e gravou; o save foi carregado escondido numa cópia da pasta e lido na memória. A pessoa 14792 voltou igual:
  - apelido Piauí (Phelipe Lobo), com a marca de regen e a personalidade sorteada;
  - CA 74 e PA 101;
  - contrato normal (tipo 2) até 2028-036, 12 meses depois da efetivação;
  - salário 100, a mediana do elenco;
  - no time principal.
- **Nas reservas, no CLZ** (17/11, o mesmo save): o Lucas efetivou um cinzento das reservas e gravou. A pessoa 16524 (Alexandre Marinho) voltou nas reservas, com contrato normal até 2028-036 e salário 100. Veio sem apelido: era um cinzento das reservas criado antes do apelido ligado, e o jogo só refaz os cinzentos das reservas nos jogos delas.
- **Com a fornada ligada, no 3.9.68** (17/11, carreira nova com `intake = 1`, Olaria): o Lucas efetivou um cinzento das reservas e gravou. O registro diz `from a dormant person`: a pessoa 42273 veio das adormecidas da fornada, sem custar um regen. Depois da carga:
  - apelido Joãozinho (Mateus Freitas), CA 87, PA 118;
  - contrato normal até 2002-354, 12 meses depois;
  - salário 476, a mediana dos 22 jogadores do Olaria;
  - nas reservas.
- **Falta:** o estoque próprio para a fornada desligada (hoje a pessoa vem da fila de regens e custa um regen).

## 7. As seleções (`manage_any_team`)

- **No 3.9.68, com o Lucas** (17/11/2026, carreira nova, banco do 3.9.68): o item Seleções apareceu no fim do seletor de nação, e São Marino (12 pessoas no banco, recusada pelo original) foi assumida. [medido na memória e no `tweaks.log`]
- **Os cinzentos da seleção:** logo depois da criação, a seleção tinha 5 convocados reais e 21 cinzentos de CA 49 a 53 (o nível pela reputação, 50; pela fórmula original, −98) e um surpresa de CA 79. Depois de gravar e carregar, sem a troca de 0x90dc6d, os cinzentos não voltavam (a seleção do humano não recebe cinzentos no original); com ela, voltaram.
- **A efetivação na seleção:** o Lucas efetivou 19 cinzentos e gravou (`SanMarino2.sav`, data 2001-361). O save foi carregado escondido e lido na memória: os 19 voltaram como jogadores reais, sem clube (+0x39 = 0), convocados (+0x24 = São Marino, cargo 0x0b), CA 51 a 79 e PA 56 a 95, todos de pessoas adormecidas da fornada.
- **No CLZ v6, com a NickDLL** (17/11): carreira automática escondida, banco grande, Brasil jogável, até 31/01/2026, sem queda nem caixa de erro; o ponto 0x90dc6d trocado (o log: "1 places changed now").
- **Falta:** um jogo marcado no calendário (São Marino não tinha nenhum até o fim de 2001) para ver a convocação de uma partida; a tela segue mostrando "5 jogadores escolhidos".
- **A 1.8** (19/11, relato do fórum de 18/11: o efetivado da seleção que não saía da lista e o erro de manager_manager.cpp 12456 na candidatura a Porto Rico). As causas lidas no código (SELECOES.md §2 e §3). Duas carreiras automáticas escondidas no 3.9.68, com o `tweaks.cfg` do pacote e `log = 1`: com `national_team_jobs = 0` até 2001-336 (as duas trocas, o `jle` de 0x69bae5 e a chamada da candidatura em 0x69cd41, "2 places changed now") e com `national_team_jobs = 1` até 2002-031 ("1 places changed now": só o `jle`), as duas sem queda nem caixa de erro. O NickPatcher não escreve nos dois pontos (`nickpatcher_vs_tweaks.py`), e o exe com o NickPatcher de 04/11 tem neles os bytes originais. **Falta:** a candidatura a uma seleção pequena e a retirada de um efetivado da lista no jogo (cliques), e medir quantas seleções pequenas ganham técnico com a chave ligada.
- **A 1.8.1** (21/11, relato do fórum de 20/11: o Efetivar aparecia em cinzentos da IA, sobretudo em semana de jogos continentais, e fazia uma cópia, deixando o cinzento lá). A causa lida no código: a `vaga_no_humano` conferia só o ponteiro na lista do humano, e a `relocate_virtual_players` (0x90e9f6) do original pode deixar a mesma linha em dois elencos (PESSOAS_NOVAS.md §4.2). Agora também o dono gravado no cinzento (+0x39 o clube, +0x24 a seleção). Uma carreira automática escondida no 3.9.68, com o `tweaks.cfg` do pacote, `grey_signing = 1` e `log = 1`, até 2001-305, sem queda nem caixa de erro. **Falta:** o perfil de um cinzento da IA numa semana de jogos continentais, no jogo (cliques).
- **As opções de 23/11, desligadas** (relatos do fórum de 22 e 23/11; prova no 3.9.68 com a DLL copiada para a bancada antes de cada carreira): `manager_offers` em duas carreiras de duas temporadas (OFERTAS_AO_TECNICO.md §5); `loan_list = spare` e `loan_level = 0.75` (EMPRESTIMOS.md §5.1) e `grey_players_template = level` (EFETIVAR_CINZENTOS.md §6.1) numa carreira de uma temporada contra outra sem elas. Todas sem queda. Uma carreira do estudo das vagas (`TWEAKS_ESTUDO=1`, lealdade 10, sem as opções novas) parou em 2001-310 na caixa `Cup..cpp 4561` (0x51f83b, na rotina das copas); não reapareceu nas outras 13 carreiras do dia, e a causa não foi investigada.
- **A 1.9** (23/11): carreira automática escondida no 3.9.68 com o `tweaks.cfg` do pacote e `log = 1` (DLL final copiada para a bancada), até 2002-153, sem queda nem caixa de erro; o log mostra as opções novas ligadas ("attributes from a template at his level"; "list spare, adults to clubs of 0.75x their reputation or more"). As medições de cada opção estão nas entradas de 23/11 acima e nos documentos de cada uma; a dos estádios alemães (duas carreiras de 2001 a 2006 com a Bundesliga, com e sem as regras) em REPUTACAO_E_PUBLICO não foi registrada: o resultado está na postagem da 1.9. `manager_offers` fica desligada. **Falta:** uma carreira com técnico humano vencedor e `manager_offers` ligada.
- **A fornada nas ligas europeias** (25/11, relato do fórum de que Bayern, Luton e um clube da Segunda B não receberam ninguém): carreira escondida com ENG GER ESP ITA até 2002-244, com a DLL da 1.9. A fornada das quatro nações saiu em 2002-169 (18 de junho): 244 clubes, 667 jovens, 8 cotas sem vaga no elenco; as nações fora da tabela das nações-chave, no dia 181. O teste curto do relato provavelmente não chegou a essa data. Também por isso: com a aposentadoria em 24/06 (dia 174) ou 1º de agosto (dia 212), os aposentados daquele ano viram regens na fornada seguinte, nos dois casos.
- **A 1.10** (25/11): carreira escondida no 3.9.68 com o `tweaks.cfg` do pacote (`log = 1` agora é o padrão) e `scout_reputation = 0`, até 2002-156, sem queda nem caixa de erro; o log de uma temporada inteira com 18 kB (com as linhas de cada cinzento eram ~100 MB); a lista de empréstimos com 35 mil marcações (47 mil na 1.9). `scout_reputation` não foi medida em carreira: a carreira automática não manda olheiros.
- **A 1.11** (30/11, tudo desligado por padrão; ENG ITA ESP, uma temporada, `TWEAKS_ESTUDO=1`, DLL copiada para a bancada antes de cada carreira): `loan_listed_willing = 1` em duas carreiras (o `tweaks.cfg` do pacote e outro com `loan_level = 0` e margem de treino 15), contra as mesmas sem ela, até 2002-169; a medição em EMPRESTIMOS.md §5.2. `regen_ca_min = 60` com o cfg do pacote até 2002-181: a fornada de 2002-169 deu 551 regens a 208 clubes, e 648 regens de 15 a 20 anos subiram para CA 60 (o PA junto quando era menor). Todas sem queda nem caixa de erro. **Falta:** `grey_signing_per_week` no jogo (pede cliques no Efetivar).
- **A 1.12** (02/12, tudo desligado por padrão): a fornada com o banco NORMAL e ENG ITA ESP jogáveis, até 2002-172 (relato do milo: a cota só na França): com a DLL 1.11, 0 clubes com cota em 2002-169; com a 1.12, 349 clubes, 949 jovens entregues, nenhum faltando. `free_development` em carreiras escondidas de ENG ITA ESP (banco MINIMUM, `TWEAKS_ESTUDO=1`) até julho de 2004 ou 2005: `original`, `free`, as misturas de 25% e 50% (descartadas), a sobra tirada só de quem sobe (descartada) e `balanced`, sem queda nem caixa de erro; a tabela em [EVOLUCAO.md](EVOLUCAO.md) §2. Uma versão do `balanced` que tirava ponto de jogadores de CA abaixo de 10 travou o jogo em 2001-278; a que saiu deixa esses de fora e passou do dia.
- **`professional_status = league`** (04/12, desligada por padrão): carreira escondida com ESP SCO POR jogáveis, banco NORMAL, `TWEAKS_ESTUDO=1`, até 2003-221 (duas viradas de temporada), sem queda nem caixa de erro; a medição em [PROFISSIONALIZACAO.md](PROFISSIONALIZACAO.md) §6. A primeira versão passava ao gancho o objeto da liga carregada em vez do registro da divisão: a reputação saía como lixo e todo clube que mudava de divisão virava profissional; corrigido antes da medição.
- **`professional_club_reputation`, `professional_status_down = league` e `professional_status_grace`** (11/12, desligadas por padrão): quatro carreiras escondidas ESP SCO POR, banco NORMAL, `TWEAKS_ESTUDO=1`, até 2003, sem queda nem caixa de erro; a medição em [PROFISSIONALIZACAO.md](PROFISSIONALIZACAO.md) §6. A primeira não teve nenhuma descida (a divisão anterior lida no +0x5b, que o jogo regrava toda temporada); um registro de diagnóstico mostrou a causa e a divisão anterior passou a vir do histórico de ligas.
- **`stadium_shrink = off`** (07/12, desligada por padrão): carreira escondida com ENG ITA ESP, banco NORMAL, `TWEAKS_ESTUDO=1`, até 2003-220, sem queda nem caixa de erro: 13 fechamentos de arquibancada impedidos em 10 clubes ([REPUTACAO_E_PUBLICO.md](REPUTACAO_E_PUBLICO.md) §5).

## 8. Limites e próximos testes

- **Cinco temporadas, uma carreira de cada configuração.** Falta repetir para ver a variação entre carreiras, e ir a 10 temporadas. As seleções ainda não entram na linha `season`.
- **Uma carreira de cada:** o jogo é aleatório; os números grandes (o teto, a concentração) vêm da regra, os pequenos (o PA máximo) variam de uma carreira para outra.
- **O acúmulo nas nações fora do jogo** (§4.3): decidir se vale um teto também ali.
- **A ordem dos próximos bancos** (Lucas, 03/11): a base de fábrica do 3.9.68 é a referência (o banco de outubro de 2026 tem o time reserva do Manchester City curto e para em `match_eng..cpp 652`, também sem os ajustes); depois o CLZ, com o Lucas; depois outros pacotes da comunidade, quando saírem.

## 9. Como reproduzir

- O `tweaks.cfg` com `log = 1`; o `tweaks.log` sai ao lado do exe.
- A carreira automática: `auto_setup.cfg` na pasta do jogo com `LANGUAGE=ENG_UK`, `DATABASE=MINIMUM`, `FOREGROUND_LEAGUES=ENG BRA ITA` (nas longas: `ENG BRA ITA ESP GER FRA` e `BACKGROUND_LEAGUES=ARG POR NED SCO`), `ENABLE_MATCH_ENGINE=NO`, `ENABLE_COMPUTER_BIDS=YES`, `ON_HOLIDAY=YES` (guarde o `game.cfg` antes e apague o `auto_setup.cfg` depois).
- Os logs brutos de cada execução (com o nome da tabela: `clzLonga2.log`, `oficialSemVaga.log`, `longaOriginal.log`, `longaLigadoV1.log`, `longaLigado2.log`, `longaClzNick.log`, `longaClzNosso.log`, `longaClzNosso2.log`, `dezOriginal.log`, `dezAjustes.log`, `dezSemInativos.log`, `dezTeto3.log`, `controleDllNova.log`, `bisect*.log`...), os `.cfg` usados e o executor dos testes (`prova_tweaks.py`) ficam em `resultados/`, fora do git.
- `tools/logs/comparar_logs.py` compara dois logs; `tools/logs/temporadas.py` monta a tabela por temporada das carreiras longas; `tools/exe/ler_retrato.py` dá nome às linhas do retrato; `tools/regens/regens_por_clube.py` lê os regens de um save.
