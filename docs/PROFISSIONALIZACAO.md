# Clubes que se profissionalizam

Estudo do pedido do joekeeno85 no fórum (post 173740, 25/11/2026): "clubs becoming professional once they hit certain triggers". Os itens 1 a 4 foram lidos na desmontagem do `cm0102.exe` 3.9.68 e no banco de dados original; a chave do item 5 foi medida em carreira (item 6).

## 1. O campo

Cada clube tem um byte de situação profissional em **+0x64** (o `ProfessionalStatus` do `club.dat`, que fica igual na memória e vai para o save): **1 = profissional, 2 = semiprofissional, 3 = amador**. O clube aponta para a sua divisão em +0x57; a divisão tem a reputação em +0x69 (a mesma do `club_comp.dat`, de 1 a 20).

## 2. Onde o jogo muda o status

Só em três lugares, e nenhum olha o clube em si (reputação, dinheiro, público):

1. **Fim da temporada, por liga** (`0x68a980`, um método da liga que percorre a tabela pelo destino +0x37 de cada linha: 0 promovido, 3 rebaixado). Cada arquivo de país chama com regras fixas. As 27 chamadas:

   | País | O que faz |
   |---|---|
   | Inglaterra | Third Division: quem não cai fica profissional. Conference: quem não sobe fica pelo menos semiprofissional |
   | Escócia | Second Division: quem cai vira semiprofissional. Third Division: quem não sobe vira semiprofissional |
   | Bélgica | primeira divisão: quem não cai fica profissional. Segunda: quem cai vira semiprofissional |
   | Dinamarca | Superliga e primeira divisão: quem não cai fica profissional. Segunda: quem cai vira semiprofissional |
   | Alemanha, Holanda, França, Rússia, Croácia, Turquia, Itália | uma divisão fixa (2. Bundesliga, Eerste Divisie, National, primeira divisão russa, as duas segundas croatas, as duas segundas turcas, as C1 e C2): quem não cai fica profissional |
   | Argentina, Brasil, Suécia | a primeira divisão (e a segunda, na Argentina e no Brasil): quem não cai fica profissional |

   "Fica profissional" só sobe o status (de 2 ou 3 para 1); "vira semiprofissional" só desce (de 1 para 2).

2. **Ao entrar numa liga** (`0x6830b0` e `0x687430`, em `league.cpp`; `0x5961d0`): um clube **amador** que entra numa divisão carregada vira **semiprofissional**. Nunca vira profissional por aqui.

3. Nada mais. **Espanha, Portugal e os demais países sem linha na tabela acima nunca mudam o status**, nem quando o clube sobe até a primeira divisão.

## 3. O que o status muda no jogo

Pelos pontos que leem o +0x64 (lista parcial, pelas comparações diretas):

- **contratos** (`staff_contracts.cpp`, `contract_manager.cpp`): no semiprofissional, o contrato sai marcado como de meio período; o amador tem regras próprias de contrato;
- **bilheteria** (0x59a860): o jogo entre dois clubes não profissionais rende menos;
- **olheiros** (0x7bcba8): a meta do clube para as estrelas do relatório cai pela metade no não profissional;
- **estádio** (0x59cfa0): a obra custa 875 por lugar no profissional (todo sentado), uns 100 nos outros;
- **regens** (0x7a6faa): no amador, o valor do contrato do regen fica limitado a 5.000;
- **técnicos** (`manager_manager.cpp`): o amador entra com outro peso na busca de técnico.

## 4. O que isso dá no banco original

Contagem do `club.dat` (profissional / semi / amador):

| Divisão | Pro | Semi | Amador |
|---|---:|---:|---:|
| Spanish Second Division | 16 | 4 | 2 |
| Spanish Second Division B (os 4 grupos) | 7 | 8 | 65 |
| Scottish First Division | 8 | 2 | 0 |
| Scottish Second / Third Division | 3 | 15 | 2 |
| French National | 5 | 6 | 9 |
| Portuguese Second Division B (os 3 grupos) | 38 | 22 | 0 |
| English Conference | 8 | 14 | 0 |

Os 6 clubes não profissionais da segunda divisão espanhola continuam assim mesmo se subirem e ganharem a liga: a Espanha não tem regra nenhuma.

## 5. A chave

`professional_status = original | league` (desligada por padrão, `original`):

- **league**: quando um clube entra numa divisão (no fim de 0x6830b0, em 0x683177, o ponto do item 2, que roda a cada subida e descida), ele fica **profissional** se a reputação da divisão for pelo menos `professional_league_reputation` (sugestão: 9, que pega as duas primeiras divisões das grandes ligas e deixa de fora a Segunda B, a Conference e a C2), e pelo menos **semiprofissional** se for pelo menos `semi_professional_league_reputation` (sugestão: 5). Só sobe; as regras de descida do original continuam.
- Só na entrada: o clube que já está na divisão e não sobe nem cai não muda (os 6 não profissionais da segunda espanhola do banco continuam assim até subirem ou caírem).
- Ainda não: um gatilho do próprio clube (virar profissional quando a reputação do clube, +0x80, passar de um valor, mesmo sem subir).

## 6. Medição

Carreira escondida com Espanha, Escócia e Portugal jogáveis, banco NORMAL, `league` com os valores sugeridos (9 e 5), de julho de 2001 a 2003-221 (duas viradas de temporada), sem queda nem caixa de erro. Com `TWEAKS_ESTUDO=1` o `tweaks.log` registra cada clube que a chave muda.

- **Viraram profissionais pela chave (6):** o Xerez, que subiu semiprofissional para a primeira divisão espanhola (reputação 19); Real Madrid B, Real Unión, Talavera e Burgos, ao entrar na segunda espanhola (12); o Stenhousemuir, ao entrar numa divisão escocesa de reputação 12. No original, os cinco espanhóis continuariam semiprofissionais para sempre.
- **Amador para semiprofissional (30):** 29 clubes ao entrar na Segunda B espanhola (8) e 1 na Segunda B portuguesa (5). Isso o original já faz com qualquer divisão carregada; com a chave, o resultado é o mesmo.
- Nenhum clube desceu pela chave, e nenhum clube que ficou na mesma divisão mudou.
