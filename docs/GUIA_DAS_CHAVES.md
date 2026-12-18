# Guia das chaves do tweaks.cfg

*English version: [GUIA_DAS_CHAVES.en.md](GUIA_DAS_CHAVES.en.md). Gerado por `tweaks-config.exe --guia pt` dos mesmos textos da ajuda do configurador; não editar à mão.*

Cada opção: o que faz, quando usar e o que acontece no jogo. Sem a linha no `tweaks.cfg`, vale o padrão indicado (o da DLL). O comentário de cada linha do `tweaks.cfg` traz o detalhe técnico.

## Fornada de regens

A fornada de regens (o Youth Intake do Football Manager; hornada no espanhol). Com ela ligada, você joga de outro jeito: os regens chegam todos de uma vez, num dia do ano, e todo clube com vaga recebe o mesmo número deles. Regen é regen: venha de um aposentado ou criado pela DLL, todos nascem pela rotina do jogo e vão para os clubes pela curva da aba Disputa dos clubes. O máximo por ano e o teto do elenco da aba Disputa dos clubes deixam de valer, porque a cota da fornada é o limite. O seu clube recebe uma mensagem do treinador da base. Só vale numa carreira NOVA.

- **Regens criados**: quando as aposentadorias não bastam para a cota de todos os clubes, a DLL cria os que faltam: a pessoa vem de uma reserva criada junto com a carreira nova (até 50 mil, conforme a folga do banco), e a ficha é a mistura de duas fichas de aposentados do país na mesma posição (as posições e os pés de uma, cada atributo de uma das duas, o PA entre os dois). Depois, nascem pela mesma rotina do jogo que qualquer regen.
- **Cota**: quantos regens um clube recebe na fornada: o número escolhido, limitado às vagas do elenco (50) no dia.
- **Fim da temporada**: o dia em que o jogo fecha a temporada de cada nação (a mesma data das finanças e das obras do estádio). Na Inglaterra é perto de junho; no Brasil, de dezembro.

### Fornada — `intake`

Liga a fornada, o "Youth Intake" do Football Manager. Regen é regen: a fornada muda só duas coisas. A data: os regens só nascem no dia da fornada (quem se aposenta espera na fila do jogo até lá). A quantidade: todo clube com vaga no elenco recebe o número escolhido abaixo. Para qual clube vai cada regen, quem decide é a curva da aba Disputa dos clubes (nível, instalações, comissão, surpresa, temperatura); o máximo por ano e o teto do elenco da aba Disputa dos clubes não valem, porque a cota da fornada é o limite. Quando as aposentadorias não bastam para todos, a DLL cria os regens que faltam, com pessoas criadas junto com a carreira e a ficha misturada de dois aposentados do país na mesma posição. Só numa carreira nova.

Valores: `0` (Desligada (regens ao longo da temporada)), `1` (Ligada (só numa carreira nova)). Padrão: `0`.

### Regens por clube em cada fornada — `intake_per_club`

Quantos regens cada clube recebe em cada fornada, limitado às vagas do elenco (50): com 2 vagas, chegam 2; sem vaga, nenhum, e o seu clube recebe uma mensagem dizendo isso. A vaga é contada no próprio dia: dá para liberar jogadores até a véspera. O seu clube recebe pela mesma regra. Os regens de um país são distribuídos do maior PA para o menor, cada um sorteado pela curva entre os clubes que ainda têm vaga na cota; os que sobram vão para a disputa normal do país.

Valores: de 1 a 20 (inteiro). Padrão: `3`.

### Dia da fornada — `intake_day`

O dia em que os regens chegam. No fim da temporada (o padrão), cada país quando a temporada dele acaba (o Brasil no começo do ano, a Inglaterra e a Itália no meio); os países fora da lista dos 35 principais do jogo recebem no dia 181. Num dia fixo (contado de 0 = 1º de janeiro; 181 = 1º de julho), todos os países juntos. No tweaks.cfg vale qualquer dia de 0 a 365.

Valores: `season_end` (Fim da temporada de cada nação), `181` (1º de julho (dia 181), para todos), `0` (1º de janeiro (dia 0), para todos). Padrão: `season_end`.

### Clubes que recebem — `intake_clubs`

Quais clubes recebem a cota: os das ligas jogáveis, ou também os das ligas de fundo que você escolheu ao criar a carreira. Os países de fora seguem o caminho original do jogo.

Valores: `playable` (Ligas jogáveis), `selected` (Também as ligas de fundo). Padrão: `playable`.

### Dia das aposentadorias — `retire_day`

O dia do ano das aposentadorias de jogadores. No jogo original, cada um se aposenta numa data própria (em geral o fim da temporada do país). Com um dia (contado de 0 = 1º de janeiro), todas as aposentadorias marcadas a partir de agora acontecem nele; um pouco antes da fornada, quem se aposenta já nasce na fornada seguinte. Vale com ou sem a fornada. No tweaks.cfg vale qualquer dia de 0 a 365.

Valores: `original` (Datas do próprio jogo), `174` (24 de junho (dia 174, uma semana antes do 1º de julho)), `212` (1º de agosto (dia 212, depois das Copas e da Copa América)), `358` (24 de dezembro (dia 358)). Padrão: `original`.

### Mensagem da fornada — `intake_news`

No dia da fornada, o seu clube recebe na caixa de entrada uma mensagem do treinador da base com todos os regens que chegaram e o parecer sobre cada um (ou o aviso de que ninguém pôde chegar por falta de vaga): se já está pronto para o time principal (comparado com o seu elenco) e até onde pode chegar. Sai na língua do jogo. As frases ficam no intake_news.txt, ao lado do exe, uma seção para cada uma das 19 línguas do jogo: dá para editar ou traduzir (português, espanhol, inglês, francês, alemão, italiano, holandês, dinamarquês, norueguês e sueco já vêm traduzidos). Sem a DLL, a mensagem aparece numa linha curta. Num jogo em que outra DLL já manda notícias pelas mesmas rotinas (o CLZ 6.1), a mensagem se desliga sozinha e a fornada segue.

Valores: `1` (Mensagem na caixa de entrada), `0` (Sem mensagem). Padrão: `1`.

### Na mensagem — `intake_news_numbers`

Mostrar também o CA e o PA de cada jovem na mensagem. Desligado, fica só o parecer do treinador, e a graça é descobrir o jogador.

Valores: `0` (Só o parecer do treinador), `1` (Parecer, CA e PA). Padrão: `0`.

## Idades dos regens

Com que idade nasce cada regen, e com quanto CA. As barras são as idades de 14 a 35: a altura é a chance de nascer com aquela idade, e o número embaixo é o teto do CA. Clique numa barra para escolhê-la e arraste para mudar a chance. Os ajustes valem para os regens que nascerem dali em diante, também num save em andamento.

- **Regen**: o jogador novo que o jogo cria quando alguém se aposenta. O jogo não cria uma pessoa do zero: reaproveita a vaga de um aposentado e a ficha de jogador de outro.
- **CA**: Current Ability, a habilidade atual (1 a 200): o quanto o jogador joga hoje.
- **PA**: Potential Ability, o potencial (1 a 200): até onde o CA pode chegar com o tempo. O regen herda o PA da ficha de jogador que recebeu.
- **Chance**: o peso de cada idade no sorteio. Não precisa somar 100: o que vale é a proporção entre as idades (a porcentagem em cima de cada barra). 0 tira a idade.
- **Teto do CA**: o CA máximo com que um jovem daquela idade nasce, o número embaixo da barra. Com teto 80 aos 17 anos, nenhum regen de 17 nasce com CA acima de 80, mesmo que o PA seja 180: ele precisa crescer. Sem teto, o CA sai só da fórmula do jogo.
- **age_18 no tweaks.cfg**: é como a idade 18 fica escrita no arquivo: "age_18 = 29.11, 100" quer dizer chance 29,11 e teto do CA 100. Cada barra é uma linha dessas, de age_14 a age_35.
- **Disputa**: a escolha do clube que recebe o jovem (aba Disputa dos clubes). Aqui ficam as duas opções que decidem quem entra nela.

### Idades dos regens — `ages`

Tabela: a idade com que os regens nascem segue a tabela de idades (as barras). Original: o sorteio do jogo (quase todos de 16 a 20). Use a tabela para regens mais novos ou mais velhos. Vale para os regens que nascerem dali em diante, também num save em andamento.

Valores: `original` (Original), `custom` (Tabela). Padrão: `original`.

### Tabela de idades — `age_14` … `age_35`

A chance de um regen nascer com cada idade (as chances não precisam somar 100) e o teto do CA naquela idade: o jovem não começa com CA acima do teto. Arraste a barra para mudar a chance; zero tira a idade.

Formato: `age_NN = chance, teto do CA`.

### Mais novos: a partir de — `younger_from_age`

"Regens mais novos" (ideia do petermf23): os que sairiam com esta idade ou mais nascem mais novos. Funciona junto com "anos a menos".

Valores: de 0 a 126 (inteiro). Padrão: `22`.

### Mais novos: anos a menos — `younger_by`

Quantos anos a menos para os regens de "a partir de" para cima. 0 desliga. Mais anos a menos = mais jovens de 16 a 20 e menos veteranos recém-gerados.

Valores: de 0 a 126 (inteiro). Padrão: `0`.

### Nações fora do jogo — `ages_out_of_game`

As nações fora do jogo com poucas pessoas no banco sorteiam idades de um jeito próprio (quase sempre 23 a 27). "A tabela também" faz essas nações usarem a sua tabela. Só muda nações cuja liga você não escolheu.

Valores: `original` (Sorteio original), `table` (A tabela também). Padrão: `original`.

### Jovens sem o teto do CA (%) — `ca_cap_skip`

Chance (%) de um jovem ignorar o teto do CA da idade dele: alguns nascem já prontos, como no jogo original (cerca de 1 em 200). Mais alto = mais jovens prontos cedo.

Valores: de 0 a 100. Padrão: `0.5`.

### CA mínimo do regen ao nascer — `regen_ca_min`

O menor CA com que um regen pode nascer. O jogo dá ao regen mais novo um CA mais baixo, então com idades menores eles nascem fracos; o patch de CA dos regens do NickPatcher muda a mesma rotina das idades, e com ele ligado as idades ficam com o patch. Com esta chave, o CA do jogo continua valendo quando for maior, o PA fica pelo menos igual ao CA novo e as reputações seguem o CA novo, como o jogo faz. Vale também para os regens da fornada. 0 = o CA do próprio jogo (o padrão).

Valores: de 0 a 200 (inteiro). Padrão: `0`.

### Idade máxima da disputa — `contest_max_age`

Até que idade o jovem vai à disputa dos clubes no jogo original (os mais velhos começam sem clube). Sem efeito com "Sem clube só sem vaga", que manda todos à disputa.

Valores: de 0 a 126 (inteiro). Padrão: `18`.

### Quem vai à disputa — `unattached`

Sem clube só sem vaga: todo jovem de nação no jogo vai à disputa e só fica sem clube se nenhum clube do país tiver vaga. Original: só os de até 18 anos vão, e 1 em 4 é descartado (muitos começam sem clube e se perdem). Recomendado: menos talentos desperdiçados.

Valores: `original` (Original), `only_if_no_room` (Sem clube só sem vaga). Padrão: `original`.

## Disputa dos clubes

Para qual clube vai o regen jovem. Quando nasce um jovem de uma nação no jogo, os clubes do país dele disputam o jogador. Aqui você escolhe a regra dessa disputa e regula o sorteio. O gráfico e a lista de chances usam um jovem de exemplo e clubes de exemplo: mexa no PA e no CA dele para ver para onde a regra o mandaria.

- **Original**: a regra do 3.9.68: os clubes de maior reputação e melhores instalações ganham quase sempre. Um grande chega a juntar mais de 10 regens numa temporada, e os pequenos quase nunca recebem.
- **Sorteio proporcional**: a regra desta DLL: cada clube do país ganha um peso, e o clube é sorteado na proporção do peso. Um clube com o dobro do peso tem o dobro da chance; ninguém tem garantia e ninguém fica excluído. O peso é nível × instalações × comissão × vaga.
- **Reputação do clube**: o tamanho do clube no jogo, de 0 a 10000 (um gigante europeu passa de 9000; um clube de bairro fica perto de 1000).
- **Alvo**: a reputação de clube que combina com o jovem: o PA dele vezes a regra do alvo (com 50, um PA 150 mira um clube de 7500). A linha amarela do gráfico.
- **Nível**: o quanto o clube está perto do alvo, de 0 a 1: a curva em sino do gráfico. No alvo vale 1; longe dele, cai.
- **Jovem de exemplo**: um jovem imaginário, só para os gráficos: mexa no PA e no CA dele para ver para onde a regra mandaria um jovem assim. Não muda o jogo nem o tweaks.cfg.
- **Clubes de exemplo**: clubes imaginários de vários tamanhos (os pontos azuis do gráfico e a lista de chances), para comparar. No jogo entram os clubes de verdade do país do jovem.
- **Surpresa**: uma parte dos jovens é sorteada sem olhar o nível do clube: o craque que surge num clube pequeno, como o Ronaldo no São Cristóvão.

### A disputa dos clubes — `rule`

Sorteio proporcional: o jovem vai para um clube do tamanho dele, sorteado pelo nível, instalações, comissão e vaga, com no máximo 2 jovens por clube por ano. Original: os grandes recolhem quase todos (até 14 numa temporada). Recomendado para carreiras equilibradas.

Valores: `original` (Original), `new` (Sorteio proporcional). Padrão: `original`.

### Alvo: reputação por ponto de PA — `target_k`

Que reputação de clube combina com o jovem: o alvo é este valor vezes o PA (50 × PA 150 = clube de 7500). Mais alto = jovens bons indo para clubes maiores.

Valores: de … a …. Padrão: `50`.

### Alvo: potencial ou o que já sabe — `target_ca`

Quanto o alvo olha o CA (o que o jovem já sabe) em vez do PA (o que pode vir a ser). 0 = só o PA; 1 = só o CA.

Valores: de … a …. Padrão: `0`.

### Largura acima do alvo — `sigma`

Quanto um clube acima do alvo ainda tem chance. Maior = os jovens se espalham por clubes de níveis mais variados; menor = vão para clubes bem do tamanho deles.

Valores: de 1 a …. Padrão: `2500`.

### Largura abaixo do alvo — `sigma_below`

O mesmo, para os clubes abaixo do alvo (0 = igual à largura de cima). Mantido menor porque as centenas de clubes pequenos de um país, somadas, levariam os jovens bons.

Valores: de 0 a …. Padrão: `1200`.

### Piso do nível — `level_floor`

A chance mínima de um clube longe do alvo (0 a 1). Acima de 0, um clube pequeno ainda pode, raramente, receber um craque.

Valores: de … a …. Padrão: `0.002`.

### Instalações: base — `facilities_base`

Quanto as instalações de base (Training) pesam: o peso é esta base mais o valor por ponto. Clubes com boa base atraem mais jovens.

Valores: de … a …. Padrão: `0.4`.

### Instalações: por ponto de Training — `facilities_k`

Quanto cada ponto de Training soma ao peso (com 0,4 e 0,06: Training 1 = 0,46; 10 = 1,00; 20 = 1,60).

Valores: de … a …. Padrão: `0.06`.

### Comissão: o pior — `staff_min`

O peso do clube cuja comissão trabalha pior com jovens ("Working with Youngsters" 1).

Valores: de … a …. Padrão: `0.8`.

### Comissão: o melhor — `staff_max`

O peso do clube cuja comissão trabalha melhor com jovens ("Working with Youngsters" 20). Deve ser maior que o do pior.

Valores: de … a …. Padrão: `1.2`.

### Elenco: teto — `squad_limit`

Clube com este número de jogadores ou mais não recebe jovem. Mais baixo = os jovens vão para clubes com elenco menor.

Valores: de 1 a 50. Padrão: `48`.

### Quanto pesa a vaga no elenco — `squad_exp`

O quanto a vaga no elenco pesa: maior = clubes com elenco curto têm muito mais chance que os de elenco quase cheio.

Valores: de … a …. Padrão: `0.5`.

### Máximo de jovens por clube por ano — `season_cap`

Quantos jovens um clube recebe no máximo a cada 365 dias pela disputa (0 = sem teto). É o que impede um clube de recolher dezenas de regens. Com 3, os elencos das ligas jogadas ficam um pouco mais cheios.

Valores: de … a …. Padrão: `2`.

### Surpresa (%) — `surprise`

Percentagem dos jovens sorteados sem olhar o nível do clube, só entre clubes das competições: o craque que surge num clube pequeno, ou o comum num grande. 0 = nunca.

Valores: de 0 a 100. Padrão: `15`.

### Clubes de divisões que não rodam — `outside_competitions`

O peso dos clubes cuja divisão não roda na sua carreira (nem como liga de fundo). 1 = iguais aos outros; 0,25 = um quarto da chance; 0 = nunca (sem clube de competição com vaga, o jovem fica sem clube). Valores baixos mantêm cheios os elencos das ligas que você joga; com poucas ligas carregadas, 1 pode servir melhor.

Valores: de 0 a 1. Padrão: `1`.

### Diferença entre os clubes (temperatura) — `temperature`

Acentua (maior que 1) ou suaviza (menor que 1) as diferenças de peso entre os clubes. 1 = o peso como calculado.

Valores: de … a …. Padrão: `1`.

## Nomes dos regens

Os nomes dos regens. Os nomes vêm do banco de dados (first_names.dat e second_names.dat, cada nome com a nação e o quanto é comum). A regra de quando o jogo usa os nomes do próprio país está no exe: só acima de 100 nomes. Com menos, ele pega emprestado de outro país, e o regen de Serra Leoa pode sair com nome de outro lugar. Aqui o país usa os próprios nomes a partir de um mínimo.

- **Pegar emprestado**: quando o país tem 100 nomes ou menos no banco, o jogo não usa os dele: tira o nome de um país de referência da mesma língua (por exemplo, da Espanha para os de língua espanhola). Alguns países não têm país de referência: o jogo sorteia 40 vezes entre todos os países atrás de um da mesma língua e, se não achar, fica com um país qualquer. A lista abaixo mostra, país por país, de onde vêm hoje.
- **Pessoas novas**: os regens, e também a comissão e os árbitros que o jogo cria: todos passam pela mesma regra de nomes.

### Os nomes das pessoas novas — `regen_names`

Os da própria nação: os regens (e a comissão e os árbitros novos) ganham nomes do próprio país sempre que o banco tiver nomes suficientes dele (o mínimo abaixo). Original: o jogo só usa os nomes do país quando há mais de 100; com menos, pega emprestado de outro país da mesma língua ou de qualquer país do mundo, e daí vêm os regens com nomes de outras nações. A aba mostra, país por país do seu banco, de onde vêm os nomes hoje e o que muda. Vale para as pessoas criadas dali em diante, também num save em andamento. Os nomes vêm do banco: nada é acrescentado ao save.

Valores: `original` (Original (só acima de 100 nomes)), `own` (Os da própria nação). Padrão: `original`.

### Nomes próprios a partir de — `regen_names_min`

Quantos nomes do país o banco precisa ter para ele usar os próprios. Quanto menor, mais países usam os próprios nomes; a lista da aba mostra quais. Abaixo do mínimo fica o empréstimo do original. Vale separado para o primeiro nome e o sobrenome.

Valores: de 1 a 101 (inteiro). Padrão: `20`.

## Público e estádio

Quanta gente vai ao estádio e quando o estádio cresce. O público é a torcida × o momento × o jogo: cresce pelo que acontece em campo e esfria quando o time volta ao esperado. A parte de cima é o público de cada jogo e da temporada; a de baixo, as obras do estádio. Cada parte tem o seu interruptor: desligado, aquela parte fica como no jogo original. O clube de exemplo no fim mostra o que os ajustes fazem com números.

- **Média de público**: quantas pessoas o clube leva por jogo, em média. É a base de cada jogo e muda no fim de cada temporada.
- **Esperado**: a posição que o próprio jogo prevê para cada clube no começo da temporada, pela força dos elencos. Ir melhor ou pior que o previsto é o que move o público.
- **Recorde**: o teto do público de um jogo comum. Clássicos, mata-matas e jogos grandes podem passar dele.
- **Piso do original**: a média que o clube teria no jogo original, calculada temporada a temporada. Quem vai mal perde o que ganhou pela nossa regra, mas nunca fica abaixo dela. Ela é guardada num arquivo ao lado do save (.publico).
- **Demanda**: quanta gente quis vir a um jogo, antes de o recorde e o estádio cortarem. É a medida de quem ficou de fora.
- **Ocupação**: o público dividido pela capacidade do estádio. 92% ou mais por duas temporadas deixam o clube apto a ampliar.

### Público — `attendance`

Liga a nossa regra do público: ele cresce com o que acontece em campo e esfria quando o time volta ao esperado. Quem termina onde se previa mantém o público; quem vai melhor cresce; quem vai pior perde só o que ganhou por esta regra, nunca ficando abaixo do que o jogo original daria. Desligado, o público é o do jogo original, qualquer que seja o resto desta parte.

Valores: `off` (Desligado (o jogo original)), `on` (Ligado (a nossa regra)). Padrão: `on`.

### Quanto a média anda até o público real — `attendance_toward_real`

No fim de cada temporada, a média do clube anda na direção do público que de fato veio. Esta é a fração do caminho: com 50%, um clube de média 10.000 que levou 14.000 por jogo passa a 12.000. 100% = a média vira o público da temporada; 0% = não anda. Clássicos e jogos grandes entram sem o acréscimo deles, para não empurrar a média.

Valores: de 0 a 100 (inteiro). Padrão: `50`.

### Quanto vale cada posição — `attendance_per_place`

Quanto cada posição acima ou abaixo da prevista pelo jogo soma ou tira da média do ano seguinte. Com 3%, terminar 4 posições acima dá +12%, e 4 abaixo dá -12% (com o piso do original, quem cai não fica abaixo do que o jogo daria).

Valores: de 0 a 20. Padrão: `3`.

### A torcida histórica que volta, por posição — `tradition_per_place`

O recorde histórico do banco mostra a torcida que o clube já teve. Quando um clube termina 2 posições ou mais acima do previsto, parte da distância entre a média e esse recorde volta, por posição. Com 2,5%: 5 posições acima = 12,5% da distância. Um clube de média 12.000 e recorde histórico de 26.000 (distância de 14.000) ganha 1.750 pessoas.

Valores: de 0 a 50. Padrão: `2.5`.

### Piso do jogo original — `attendance_floor`

Ligado: quem vai mal perde o que ganhou por esta regra, mas nunca fica abaixo da média que teria no jogo original. Essa média do original é calculada temporada a temporada e guardada num arquivo ao lado do save (.publico). Desligado, quem vai mal cai pelo valor por posição, mesmo abaixo do original.

Valores: `off` (Desligado), `on` (Ligado). Padrão: `on`.

### Teto: divisões fracas (nível até 7) — `attendance_cap_weak`

O máximo que a média da temporada pode chegar nas divisões fracas (nível até 7), em pessoas por ponto de nível da divisão. Com 2.000 numa divisão de nível 3, o teto é 6.000. 0 = sem teto. O jogo original usa 2.000.

Valores: de 0 a 1000000 (inteiro). Padrão: `0`.

### Teto: divisões médias (nível 8 a 12) — `attendance_cap_mid`

O mesmo teto para as divisões médias (nível 8 a 12). Com 3.000 numa divisão de nível 10, o teto é 30.000. 0 = sem teto. O original usa 3.000.

Valores: de 0 a 1000000 (inteiro). Padrão: `0`.

### Teto: divisões fortes (nível 13 ou mais) — `attendance_cap_strong`

O mesmo teto para as divisões fortes (nível 13 ou mais). Com 5.000 numa divisão de nível 16, o teto é 80.000. 0 = sem teto. O original usa 5.000.

Valores: de 0 a 1000000 (inteiro). Padrão: `0`.

### Corte nas divisões de nível até 4 — `weak_league_limit`

Nas divisões de nível 4 ou menos, o público de cada jogo acima deste limite (em pessoas por ponto de nível) é cortado: fica só a parte escolhida abaixo. Com 1.500 numa divisão de nível 3, o limite é 4.500. É o que impede um clube popular de divisão baixa de encher o estádio. 0 = sem corte. O original usa 1.500.

Valores: de 0 a 1000000 (inteiro). Padrão: `0`.

### O que fica acima do corte — `weak_league_keep`

Quanto do público acima do corte continua indo ao jogo. Com 20% (o original), 10.000 pessoas querendo ir a um jogo com limite de 4.500 viram 4.500 + 20% de 5.500 = 5.600.

Valores: de 0 a 100 (inteiro). Padrão: `20`.

### Recorde do clube — `attendance_record`

O recorde do clube é o teto do público de um jogo comum. No original ele é o do banco de dados e só sobe com título ou acesso: o clube que faz uma ótima temporada sem ganhar nada fica preso nele. Com "o maior público que de fato veio", o recorde acompanha os jogos de verdade (clássicos, mata-matas e jogos grandes passam do recorde e o levantam).

Valores: `fixed` (O do banco (só título ou acesso o sobem)), `real` (O maior público que de fato veio). Padrão: `real`.

### Gente de fora que vira recorde — `pent_up_demand`

Quando mais gente quis vir a um jogo do que o recorde deixou, esta parte de quem ficou de fora vira recorde novo para os próximos jogos. Com 10%, 10.000 pessoas de fora sobem o teto em 1.000. É assim que um clube em ascensão abre espaço jogo a jogo, sem crescer do nada: só cresce quem tem gente ficando de fora.

Valores: de 0 a 100. Padrão: `10`.

### Teto do mata-mata — `knockout_ceiling`

Num mata-mata (copa nacional, fases finais, continental) o interesse é maior. "Só o estádio" deixa o público ir até a capacidade; com "o recorde do clube", o mata-mata fica preso ao mesmo teto de um jogo comum, como no original.

Valores: `record` (O recorde do clube (como num jogo comum)), `stadium` (Só o estádio). Padrão: `stadium`.

### Jogo grande pela tabela — `title_race`

O jogo de liga entre dois clubes que ainda podem ser campeões leva mais gente, cada vez mais perto do fim da temporada. Se o jogo também for clássico, os dois efeitos se somam. Ninguém precisa configurar rivais: quem decide é a tabela.

Valores: `off` (Desligado), `on` (Ligado). Padrão: `on`.

### A mais na última rodada — `title_race_max`

Quanto a mais vai a um jogo de liga entre dois clubes que ainda podem ser campeões, na última rodada. O acréscimo cresce ao longo da temporada: no meio dela, é a metade. Com 50%, um jogo de 20.000 pessoas vai a 30.000 na reta final.

Valores: de 0 a 300 (inteiro). Padrão: `50`.

### A mais num 1º × 2º — `title_race_top2`

O acréscimo extra quando os dois são o 1º e o 2º. Soma-se ao de cima: 50% + 25% = até 75% a mais. Se o jogo também for clássico, o acréscimo do clássico do jogo (50%) multiplica por cima.

Valores: de 0 a 300 (inteiro). Padrão: `25`.

### Estádio — `stadium`

Liga a nossa regra do estádio: só amplia quem lota de forma sustentada e tem dinheiro, do tamanho que a demanda pede e pagando um preço de verdade. Desligado, o estádio é o do jogo original.

Valores: `off` (Desligado (o jogo original)), `on` (Ligado (a nossa regra)). Padrão: `on`.

### Lugares sentados somam na capacidade — `stadium_seating_growth`

No original, quando um clube não amplia, ele converte lugares em pé em sentados, e o jogo soma os lugares novos também na capacidade: o estádio com espaço em pé cresce todo ano sozinho, mesmo vazio (nas nossas carreiras, o do Bahia passou de 115 mil para 134 mil com o público caindo). "Não cresce sozinho" tira esse crescimento.

Valores: `on` (Cresce sozinho, mesmo vazio (original)), `off` (Não cresce sozinho). Padrão: `off`.

### Arquibancada fechada na crise financeira — `stadium_shrink`

No original, o clube endividado por muito tempo fecha parte de uma arquibancada (a capacidade cai e os lugares voltam ao teto de expansão), e isso se repete enquanto durar a dívida, até uns 2.750 lugares: clube de primeira divisão com estádio de 2.500. Fechar não economiza dinheiro nenhum. Não encolhe: o estádio fica como está; o resto da crise continua igual (o treino pode cair e o aquecimento pode ser retirado).

Valores: `on` (Encolhe na crise (original)), `off` (Não encolhe). Padrão: `on`.

### Ampliar pela reputação — `stadium_reputation_trigger`

No original, um clube de reputação alta amplia o estádio mesmo sem público para isso. "Só por ocupação" deixa a ampliação depender só do estádio cheio.

Valores: `on` (Amplia só pela reputação (original)), `off` (Só por ocupação). Padrão: `off`.

### Ocupação para a temporada contar como cheia — `stadium_occupancy_min`

A ocupação média que uma temporada precisa ter para contar como cheia. O original usa 92%. Com 80%, estádios menos lotados também ficam aptos a ampliar.

Valores: de 10 a 100 (inteiro). Padrão: `92`.

### Temporadas cheias seguidas para poder ampliar — `stadium_full_seasons`

Quantas temporadas cheias seguidas o clube precisa para poder ampliar (de 1 a 10). O original usa 1. Com 2, uma temporada boa não basta: é preciso sustentar. A contagem vai no arquivo ao lado do save. Poder ampliar não é ampliar: ainda é preciso dinheiro acima da reserva.

Valores: de 1 a 10 (inteiro). Padrão: `2`.

### O que conta na ocupação — `stadium_occupancy`

O que entra na conta da ocupação. "Todos os jogos em casa" conta também copas e competições continentais: o clube que lota o mata-mata da Libertadores conta isso a favor do estádio novo.

Valores: `league` (Só os jogos da liga (original)), `all` (Todos os jogos em casa). Padrão: `all`.

### Reserva de caixa que a obra não toca — `stadium_reserve`

O dinheiro que o clube guarda: a obra só usa o saldo acima disso. O original usa 5,25 milhões. Num banco com mais dinheiro (como o do CLZ), vale subir na mesma proporção.

Valores: de 0 a … (inteiro). Padrão: `5250000`.

### Tamanho da obra — `stadium_size`

Quantos lugares a obra acrescenta. "O que a demanda medida pede": a média de gente que quis vir nos jogos em casa, até o teto do estádio. O tamanho fixo do jogo dá 21 mil lugares a quem tem dinheiro, precise ou não.

Valores: `original` (O tamanho fixo do jogo), `demand` (O que a demanda medida pede). Padrão: `demand`.

### Custo por lugar novo — `stadium_seat_cost`

Quanto custa cada lugar novo, no dinheiro do banco que você joga. Automático: 1.500 por lugar no banco de 2001 (uma obra real da época custava de 1.000 a 3.500 libras por lugar), na proporção do caixa dos clubes grandes do banco carregado; num banco com o triplo de dinheiro, a obra custa o triplo. Um número fixa o valor por lugar. O do jogo (uns 100 por lugar) é tão barato que qualquer clube rico amplia sem sentir.

Valores: `original` (O do jogo (uns 100 por lugar)), `auto` (Automático, pelo caixa do banco). Padrão: `auto`.

### Estádio sem teto no banco — `stadium_ceiling_zero`

Cada estádio tem no banco um teto de expansão (o que a cidade comporta), mas a maioria vem com zero. No original, esse teto sobe 1.500 por ano sem critério. "Pela demanda medida": o teto passa a ser a capacidade mais o que a demanda justifica.

Valores: `original` (Sobe 1.500 por ano (original)), `demand` (Pela demanda medida). Padrão: `demand`.

### Maior estádio que ainda amplia — `stadium_max`

Acima desta capacidade, o estádio não amplia mais. O próprio jogo usa 125 mil.

Valores: de 1000 a 10000000 (inteiro). Padrão: `125000`.

## Aposentadoria

A aposentadoria dos jogadores sem clube que ninguém quer. Todo regen nasce da ficha de um aposentado: aposentar mais cedo o veterano parado faz nascer mais jovens, sem mudar o total de pessoas nem o formato do save. O gráfico mostra a chance de aposentar por idade, para um jogador de exemplo.

- **Inativo**: jogador sem clube há muito tempo, que nenhum clube contrata.
- **Verificação**: o jogo testa as aposentadorias quatro vezes por ano (dias 0, 80, 173 e 250). A chance do gráfico é por verificação.
- **Reputação**: a fama do jogador, de 0 a 10000. Quem tem reputação baixa se aposenta mais fácil.
- **Reputação de exemplo**: um jogador imaginário, só para o gráfico: mude a reputação para ver a chance de aposentar por idade. Não muda o jogo.
- **Regra original**: a linha tracejada: no 3.9.68, depois de 365 dias sem clube, a chance é 750 / reputação, em qualquer idade.

### Aposentar os inativos — `retire_idle_players`

O jogador sem clube que ninguém quer se aposenta mais cedo, e a ficha dele vira um regen semanas depois. Resultado: mais jovens e menos veteranos parados no mercado. Num pacote que barra aposentadorias (o RetirePatchV4 do NickPatcher), quase não age.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Dias sem clube — `idle_days`

Quantos dias sem clube antes de a regra dos inativos valer. Menos dias = aposentadorias mais rápidas.

Valores: de 0 a … (inteiro). Padrão: `180`.

### Idade mínima — `idle_min_age`

A partir de que idade a regra dos inativos vale. Abaixo dela, fica a regra original do jogo.

Valores: de 0 a 126 (inteiro). Padrão: `28`.

### Reputação-limite — `idle_rep`

A reputação até a qual o inativo se aposenta: quem tem reputação menor sai quase sempre; quem tem mais, raramente. Mais alto = mais aposentadorias.

Valores: de 0 a …. Padrão: `1500`.

### A mais por ano de idade — `idle_rep_per_year`

Quanto a reputação-limite sobe por ano acima da idade mínima: os mais velhos se aposentam mais fácil.

Valores: de 0 a …. Padrão: `250`.

### Evolução do CA — `free_development`

No original, depois da evolução de cada dia, o jogo devolve aos jogadores os valores de CA do mundo de quando o jogo foi carregado, na nova ordem: um jogador só sobe se outro descer, e quem está perto do PA perde lugar todo dia (medido: a menos de 5 do PA, −13,6 a −19 de CA no ano seguinte; o CA para a uns 15–20 do PA). Equilibrada: cada jogador fica com a própria evolução (forma, treino, idade, técnicos), ainda limitada pelo PA, e o total de CA do mundo continua o do original, tirado de todos por igual: perto do PA, −1,2 por ano, e o CA médio do mundo estável. Livre: sem redistribuição nenhuma; o mundo fica mais forte (o CA médio sobe uns 4 por ano, e metade dos jogadores de 24 a 29 anos chega ao PA em três temporadas).

Valores: `original` (Original (redistribuição diária)), `balanced` (Equilibrada (total do mundo igual)), `free` (Livre (o mundo fica mais forte)). Padrão: `original`.

### Clubes que viram profissionais — `professional_status`

Original: o jogo só muda a situação de um clube (profissional, semiprofissional, amador) por regras fixas de alguns países no fim da temporada (Inglaterra, Escócia, Alemanha, Itália...), e o amador que entra numa divisão vira semiprofissional. Espanha, Portugal e outros nunca mudam: um semiprofissional que sobe à primeira divisão continua semiprofissional. Pela divisão: quando um clube entra numa divisão (subindo ou caindo), fica profissional se a reputação da divisão for pelo menos a do campo abaixo, e pelo menos semiprofissional pelo segundo campo. Só sobe (as descidas ficam com a chave de baixo). Vale a partir da próxima subida ou descida.

Valores: `original` (Original (regras fixas de alguns países)), `league` (Pela divisão (quem entra numa divisão forte)). Padrão: `original`.

### Profissional a partir da reputação da divisão — `professional_league_reputation`

A reputação mínima da divisão (1 a 20) para o clube que entra nela virar profissional. 9 pega as duas primeiras divisões das grandes ligas (Espanha 19 e 12, Inglaterra 18 e 12) e deixa de fora a Segunda B (7 e 8), a Conference (3) e a C2 (6).

Valores: de 1 a 20 (inteiro). Padrão: `9`.

### Semiprofissional a partir da reputação da divisão — `semi_professional_league_reputation`

A reputação mínima da divisão (1 a 20) para o clube amador que entra nela virar pelo menos semiprofissional.

Valores: de 1 a 20 (inteiro). Padrão: `5`.

### Profissional a partir da reputação do clube — `professional_club_reputation`

Gatilho do próprio clube: na virada de cada temporada, o clube com pelo menos esta reputação (0 a 10.000; Barcelona e Juventus 10.000, um clube médio da terceira inglesa 4.000) vira profissional, mesmo sem mudar de divisão. Só sobe. 0 desliga.

Valores: de 0 a 10000 (inteiro). Padrão: `0`.

### Semiprofissional a partir da reputação do clube — `semi_professional_club_reputation`

Na virada de cada temporada, o clube amador com pelo menos esta reputação (0 a 10.000) vira semiprofissional. 0 desliga.

Valores: de 0 a 10000 (inteiro). Padrão: `0`.

### Clubes que deixam de ser profissionais — `professional_status_down`

Original: as regras fixas de fim de temporada de alguns países também rebaixam a situação (Escócia, Bélgica, Dinamarca: quem cai de certas divisões vira semiprofissional). Nunca desce: essas descidas não valem mais; quem virou profissional fica. Pela divisão: também sem as descidas do original; o clube profissional que veio de uma divisão de reputação pelo menos a de "Profissional a partir da reputação da divisão" e está numa mais fraca vira semiprofissional depois das temporadas de carência. A reputação do clube, se ligada, vem depois: um clube famoso continua profissional.

Valores: `original` (Original (regras fixas de alguns países)), `keep` (Nunca desce), `league` (Pela divisão (quem cai para uma divisão fraca)). Padrão: `original`.

### Temporadas de carência na divisão fraca — `professional_status_grace`

Com a descida pela divisão: quantas temporadas completas o clube profissional passa na divisão fraca antes de virar semiprofissional (0 = na primeira virada depois de cair). Contadas pelo histórico de ligas do clube.

Valores: de 0 a 50 (inteiro). Padrão: `0`.

### Proteger os jovens: menores de — `protect_young_unemployed`

Abaixo desta idade, nenhum jogador sem clube se aposenta pela regra dos inativos. 0 = sem proteção (o padrão: o jogo já dá 365 dias ao jovem sem clube). Proteger os jovens diminui a reciclagem em regens.

Valores: de 0 a 126 (inteiro). Padrão: `0`.

## Jogadores cinzentos

Os jogadores cinzentos. Antes de cada partida (e quando você abre um elenco), o jogo completa os elencos curtos com jogadores virtuais, que aparecem em cinza e ninguém pode contratar. O original dá a eles uma habilidade tirada da reputação do clube, por uma conta que despenca: nos clubes médios e pequenos ela sai negativa, e o motor da partida trata isso como o pior jogador possível. Aqui eles podem vir no nível do próprio clube.

- **Jogador cinzento**: um jogador virtual que o jogo cria só para completar o elenco: aparece em cinza, não tem contrato e não pode ser contratado. Some quando o clube volta a ter jogadores.
- **CA**: Current Ability, a habilidade atual (1 a 200): o quanto o jogador joga hoje.
- **Nível do clube**: o maior entre dois valores: a média de CA dos 16 melhores jogadores de verdade do elenco (com pelo menos 5), e uma conta pela reputação que sobe com ela e nunca fica negativa (reputação × 0,016 + 20; seleção, reputação / 100 + 40). A reputação segura o clube grande de uma liga que você não carregou, que tem poucos jogadores no banco.
- **Variação**: quanto o CA de cada cinzento pode ficar acima ou abaixo do nível do clube, sorteado para cada um.

### O nível dos cinzentos — `grey_players`

No nível do clube: cada jogador cinzento (os virtuais que o jogo põe para completar o elenco antes da partida) tem o nível do próprio clube, com a variação escolhida abaixo. Original: a conta do jogo, que tira o nível da reputação e despenca nos clubes médios e pequenos (numa carreira de teste, 63% dos cinzentos saíram com CA negativo, o pior jogador possível). O mesmo clube continua recebendo os mesmos cinzentos: só o CA muda. Vale a partir da próxima partida, também num save em andamento.

Valores: `original` (Original (a conta do jogo)), `squad` (No nível do clube). Padrão: `original`.

### Variação em volta do nível — `grey_players_spread`

Quanto o CA de cada cinzento pode ficar acima ou abaixo do nível do clube. Com ± 5, num clube de nível 82 os cinzentos vêm de 77 a 87. ± 0 deixa todos iguais ao nível; mais variação, cinzentos mais diferentes entre si. No tweaks.cfg fica a largura total (± 5 = 10).

Valores: de 0 a 100 (inteiro). Padrão: `10`.

### Os atributos dos cinzentos — `grey_players_template`

Do nível do cinzento: os atributos do cinzento vêm de um jogador da mesma posição com CA perto do dele (a até 8, 16 ou 32). Original: o jogo copia os atributos de qualquer jogador da posição no banco, de qualquer nível, e só troca o CA; com o CA no nível do clube, um cinzento da quinta divisão podia ter atributos de primeira divisão (um atacante com 20 em finalização no meio de um elenco fraco). O mesmo clube continua recebendo o mesmo cinzento na mesma vaga. Só com os cinzentos no nível do clube.

Valores: `original` (Original (de qualquer nível)), `level` (Do nível do cinzento). Padrão: `original`.

### Surpresa (%) — `grey_players_surprise`

A chance de um cinzento nascer acima do nível do clube: o jogador que se destaca no meio dos outros. Ele sai do mesmo sorteio do jogo, que é fixo por clube e posição: o cinzento-surpresa é o mesmo a cada partida enquanto a vaga existir, e dá para efetivá-lo. Só com os cinzentos no nível do clube. 0 = nunca.

Valores: de 0 a 100 (inteiro). Padrão: `2`.

### Surpresa: a partir de (CA acima do nível) — `grey_players_surprise_min`

O menor bônus da surpresa: quanto acima do nível do clube, no mínimo, nasce o cinzento-surpresa. Com 15 a 35, num clube de nível 64 a surpresa vem de 79 a 99.

Valores: de 0 a 200 (inteiro). Padrão: `15`.

### Surpresa: até (CA acima do nível) — `grey_players_surprise_max`

O maior bônus da surpresa: quanto acima do nível do clube, no máximo, nasce o cinzento-surpresa.

Valores: de 0 a 200 (inteiro). Padrão: `35`.

### O nome dos cinzentos — `grey_players_names`

Apelido: cada cinzento ganha um apelido de uma palavra da nação do clube (Bruninho, Thiaguinho, Murilo), e o jogo mostra o apelido no lugar do nome, como faz com os jogadores reais; nome e sobrenome também passam a ser de uma palavra. Ficam de fora os apelidos que alguma pessoa real do banco já usa, para não nascer um craque famoso num clube pequeno. Original: o nome e o sobrenome que o jogo sorteia, muitas vezes compostos (Geovane Antonio Rodrigues Nunes). Vale para os cinzentos de todos os clubes; o mesmo clube continua recebendo o mesmo cinzento na mesma vaga, e o efetivado leva o apelido.

Valores: `original` (Original (nome e sobrenome do banco)), `nickname` (Apelido de uma palavra). Padrão: `original`.

### Efetivar os cinzentos do seu clube — `grey_signing`

No perfil de um cinzento do seu clube aparece o botão Ação com o item Efetivar. Ao clicar, ele vira um jogador de verdade, com o mesmo nome, idade, nação, posições e atributos; o CA fica pelo menos no nível do clube, o PA ganha espaço pela idade, a personalidade é sorteada e ele leva a marca de regen (os editores o acham em "Só regens"). Ele fica no time em que estava (principal ou reservas), com um contrato normal dos meses e do salário escolhidos abaixo. Na seleção (com Assumir qualquer seleção), ele fica sem clube e convocado, sem contrato. Só para o técnico humano: a IA segue usando cinzentos como hoje. A pessoa vem das que sobram da fornada; sem a fornada, de um aposentado da fila de regens (um regen a menos).

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Contrato do efetivado (meses) — `grey_signing_months`

A duração do contrato do efetivado, em meses, a partir do dia da efetivação. É um contrato normal, com data de fim (não o mensal).

Valores: de 1 a 60 (inteiro). Padrão: `12`.

### Efetivações por semana (0 = sem limite) — `grey_signing_per_week`

Quantos cinzentos você pode efetivar por semana do jogo. Atingido o limite, o item Efetivar some dos perfis até passar uma semana. 0 = sem limite (o padrão). Um ou dois por semana deixam o Efetivar como reforço, não como um elenco inteiro de uma vez.

Valores: de 0 a 50 (inteiro). Padrão: `0`.

### O nível do efetivado — `grey_signing_level`

Com que nível o efetivado sai. No nível do elenco (o padrão): o CA fica pelo menos no nível do clube, e o efetivado jovem de um clube grande sai titular pronto. Abaixo do nível pela idade: o CA sai numa fração do nível, 55% até os 16 anos e 5 pontos a mais por ano (17: 60%, 18: 65%, 21: 80%, 24: 95%), até 100% aos 25. O PA continua ao menos no nível do elenco, mais o espaço pela idade: o jovem chega como promessa, que pode chegar ao nível do time. O salário cai pela fração ao quadrado (17 anos: 36% do salário escolhido abaixo), e a reputação, que sai do CA, também.

Valores: `squad` (No nível do elenco), `age` (Abaixo do nível pela idade (promessa)). Padrão: `squad`.

### Salário do efetivado (% da mediana do elenco) — `grey_signing_wage`

O salário do efetivado, em % da mediana dos salários do seu elenco (sem os regens). 100 = o que o jogador do meio do seu elenco ganha. O padrão do jogo para um regen era alto demais num clube pequeno: no Friburguense, 250 contra 100 do elenco.

Valores: de 10 a 300 (inteiro). Padrão: `100`.

### Assumir qualquer seleção (com cinzentos) — `manage_any_team`

Qualquer seleção principal pode ter técnico humano: na criação da carreira (o item Seleções no fim do seletor de nação) e durante ela. O original só deixa assumir a seleção de uma nação com mais de 150 pessoas no banco: Porto Rico, São Marino e outras pequenas ficavam de fora. A seleção do técnico humano também passa a receber cinzentos para completar a lista, como um clube (no original, só a IA os recebia, e uma seleção pequena nunca completava a convocação); com Efetivar ligado, dá para efetivá-los. As seleções do segundo conjunto (a sub-21) seguem a regra original. A candidatura à vaga de uma seleção pequena abre a vaga dela (só essa: as outras seguem o original; para todas, a chave Vagas de técnico em todas as seleções).

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Vagas de técnico em todas as seleções — `national_team_jobs`

Toda seleção pode ter vaga de técnico, como as grandes. O original só abre vaga na seleção de uma nação com mais de 1.000 pessoas no banco: as pequenas (Porto Rico, Comores, São Marino...) nunca têm, e o lugar do técnico fica como está. Ligada, o jogo abre essas vagas desde o começo da carreira e a IA contrata técnicos para elas, tirando-os de clubes e de outras seleções: muda o mundo inteiro, com ou sem você lá. Candidatar-se à vaga de uma seleção pequena com Assumir qualquer seleção já funciona sem esta chave. Desligada por padrão.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Propostas de emprego pelo mérito (experimental) — `manager_offers`

Experimental. O técnico humano passa a ser candidato de verdade às vagas de técnico de clube. No original, o jogo só oferece emprego quando você vence a disputa da vaga contra todos os técnicos da IA, e o avalia como se fosse um técnico da IA que precisa querer vir: sem interesse nos primeiros 14 meses no cargo, só aceitando subir, e com a nota feita só da reputação (a parte dos atributos, que a IA tem, é pulada para o humano). Ligada: aceitar ou não é decisão sua quando a proposta chega, então o único freio é ser um passo acima (você está desempregado, ou o clube tem reputação maior que o seu); e o clube o avalia pelo mérito, com o que o próprio jogo registra: a confiança da sua diretoria, o seu aproveitamento e os seus títulos e taças. Os filtros do clube (estrangeiros, ligas em andamento) e as vagas de seleção ficam como no original.

Valores: `1` liga, `0` desliga. Padrão: `0`.

## Empréstimos e trava

Quem sai emprestado. No jogo original, o dono da IA recusa quase todo pedido de empréstimo, e o jovem que não joga fica parado. Aqui o dono empresta quem sobra, olhando os minutos que o jogador teria e a cobertura que fica no elenco, e os clubes procuram jovens para jogar. Os números da direita são de carreiras de teste com todas as ligas. As regras são uma proposta: o guia (docs/EMPRESTIMOS.md) explica cada uma, para a comunidade sugerir mudanças.

- **Linha**: goleiro, defesa (líbero, zagueiro, ala), meio (volante, meia, meia ofensivo) ou ataque: a que tem a melhor nota de posição do jogador.
- **Estatuto no elenco**: o papel no contrato: Key (titular absoluto), Regular starter (titular), rotação, reserva, jovem promessa... Key nunca sai emprestado.
- **Cobertura**: os jogadores da mesma linha que ficam no clube com CA à altura do emprestado.
- **Vontade**: a nota do jogo (0 a 10) para o quanto o jogador quer ir para um clube. Pesa a reputação, o salário, a nação, a personalidade.
- **Lista de empréstimos**: os jogadores que o dono marca como disponíveis para empréstimo: só eles entram nas listas de procura dos outros clubes.

### Empréstimos — `loans`

Liga as nossas regras de empréstimo. O dono da IA empresta quem sobra: o jovem que não é titular vai para onde joga, o jogador do elenco vai quando há quem o cubra, e quem está fora do país pode voltar para casa. O titular absoluto (Key) nunca sai. As decisões do seu clube continuam suas. Desligado, os empréstimos são os do jogo original, em que o dono quase sempre recusa.

Valores: `off` (Desligado (o jogo original)), `on` (Ligado (a nossa regra)). Padrão: `on`.

### Jovem até — `loan_youth_age`

Até esta idade, o jogador que não é titular absoluto conta como jovem: a ideia é rodar, então ele sai sem o dono precisar de cobertura no elenco. Mesmo assim, só vai para onde jogaria (as duas chaves de baixo) e para um treino não muito pior.

Valores: de 15 a 30 (inteiro). Padrão: `21`.

### O jovem vai para onde seria até o — `loan_youth_top`

O jovem só vai para um clube onde seria um dos N melhores da linha dele (goleiro, defesa, meio ou ataque), pelo CA. Com 2, ele seria o primeiro ou o segundo da posição: vai jogar. Com 1, só onde seria titular. É também quem a procura por jovens favorece.

Valores: de 1 a 11 (inteiro). Padrão: `2`.

### Os outros vão para onde seriam até o — `loan_others_top`

O mesmo para os mais velhos: o jogador só vai para um clube onde seria um dos N melhores da linha. Ninguém vai emprestado para sentar no banco.

Valores: de 1 a 11 (inteiro). Padrão: `2`.

### Treino do destino: até quanto pior — `loan_training_margin`

O treino forma o jogador mais que os jogos (é o que as carreiras de teste mostram). O jovem só vai para um clube com Treino de ao menos o do dono menos este número. Com 3, um jovem do Flamengo (Treino 15) pode ir para um clube de Treino 12. Com 0, só para treino igual ou melhor: menos jovens emprestados, cada um num lugar melhor. A volta para casa não olha o treino.

Valores: de -20 a 20 (inteiro). Padrão: `3`.

### Cobertura para emprestar um titular — `loan_cover_regular`

Para emprestar um titular (Regular starter), o dono precisa ficar com este número de jogadores da mesma linha à altura dele (veja a chave de baixo). É o caso do Flamengo com três volantes bons: um deles pode sair.

Valores: de 0 a 10 (inteiro). Padrão: `2`.

### Cobertura para emprestar rotação e reserva — `loan_cover_backup`

O mesmo para o jogador de rotação ou reserva: quantos da mesma linha à altura dele o dono precisa manter. A volta para casa precisa de um a menos.

Valores: de 0 a 10 (inteiro). Padrão: `1`.

### Quem cobre: CA de ao menos — `loan_cover_ratio`

O que é "à altura dele": quem cobre precisa de CA de ao menos esta porcentagem do CA do jogador emprestado. Com 90, quem cobre um jogador de CA 120 precisa de CA 108 ou mais.

Valores: de 0 a 200 (inteiro). Padrão: `90`.

### O dono não empresta com até — `loan_squad_min`

O piso do elenco: com este número de jogadores ou menos no clube, o dono não empresta (nem põe na lista de empréstimos). Sem ele (0), as carreiras de teste caíram: um clube emprestou até ficar sem time e o jogo parou com "Only 10 away players".

Valores: de 0 a 50 (inteiro). Padrão: `20`.

### Vontade mínima para a IA pedir — `loan_request_willingness`

A IA só pede um jogador emprestado se a vontade dele de ir for ao menos este número (a mesma nota de vontade do jogo, de 0 a 10). O original pede 3,5. Mais baixo, mais pedidos chegam ao dono.

Valores: de 0 a 10. Padrão: `2.75`.

### Pedidos de empréstimo da IA — `loan_requests`

Quantas vezes mais a IA tenta pedir empréstimo, comparado com o original (1, 2, 4, 8...: o sorteio só aceita potências de 2). Com 2, o dobro de tentativas.

Valores: de 1 a 64 (inteiro). Padrão: `2`.

### Vontade de voltar para casa — `loan_home`

O jogador que está fora do país topa mais ir emprestado para um clube da nação dele: o brasileiro na Europa que volta ao Brasil. A volta para casa também precisa de um a menos de cobertura e não olha o treino. 1 = o original.

Valores: de 0.1 a 10. Padrão: `2`.

### Vontade de ir para onde joga — `loan_playing_time`

O jogador topa mais ir emprestado para onde seria o primeiro ou o segundo da linha: minutos. 1 = o original.

Valores: de 0.1 a 10. Padrão: `1.3`.

### Quem entra na lista de empréstimos — `loan_list`

Quem o dono da IA põe na lista de empréstimos, onde os outros clubes procuram. Quem o dono emprestaria: todo jogador que a regra do dono aceitaria emprestar, titulares inclusive (num elenco grande, quase todo mundo, até as estrelas). Só quem sobra no clube: estatuto de rotação para baixo e fora dos primeiros da linha dele no clube (goleiros 2, defesa 5, meio 5, ataque 3). Medido numa temporada: as marcações na lista caem 45%.

Valores: `any` (Quem o dono emprestaria), `spare` (Só quem sobra no clube). Padrão: `any`.

### O nível do clube de destino — `loan_level`

O jogador adulto (acima da idade de jovem) só vai emprestado a um clube com reputação de pelo menos este tanto × a reputação dele em casa: um jogador da primeira divisão não vai para a quinta. O jovem segue a margem de treino. 0 = sem limite. Medido numa temporada com 0,75: os adultos emprestados a um clube muito menor que eles caem de 549 para 60.

Valores: de 0 a 2. Padrão: `0`.

### O listado aceita ir — `loan_listed_willing`

O jogador que o próprio clube pôs na lista de empréstimo aceita ir para um clube que passe pelo nível do destino (o jovem também) e, o jovem que não volta para casa, pela margem de treino. No original, a vontade dele cai abaixo de 1 quando o clube que pede é muito menor que o dele, e quase nenhum listado ia. Medido numa temporada (Inglaterra, Itália, Espanha, com o tweaks.cfg do pacote): uns 2,7 empréstimos por clube da IA, contra 0,4. Com o nível em 0, os jogadores dos grandes podem descer várias divisões.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### A fama no julgamento dos seus olheiros (%) — `scout_reputation`

Quanto da fama do jogador entra no julgamento dos olheiros do seu clube. No original, a estimativa do olheiro sobre a habilidade ou o potencial de um jogador mistura o valor real com a reputação dele; quanto é fama depende do julgamento do olheiro (com 10, um quarto). No começo do jogo os bons são as estrelas do banco, e a fama ajuda; anos depois, os bons são regens jovens e desconhecidos, e a fama atrapalha: um regen de potencial 190 pode parecer 140, e os relatórios de 5 estrelas somem. 100 = o original; 0 = só a habilidade, com o erro que já depende do olheiro. As estrelas continuam relativas ao seu clube. A IA julga como no original.

Valores: de 0 a 100 (inteiro). Padrão: `100`.

### Procura por jovens — `loan_youth_demand`

Quando um clube da IA escolhe quem pedir numa vaga de empréstimo, o jovem que jogaria ali (entre os primeiros da linha, indo para casa ou para um treino dentro da margem) vale este tanto a mais na nota. Sem isso, os adultos que sobram ganham as vagas e os jovens emprestados caem pela metade. 1 = o original.

Valores: de 0.1 a 10. Padrão: `3`.

### O titular barrado perde de felicidade — `loan_unhappiness`

O caso do jogador que quer ir e o dono não deixa: quando um clube bem maior pede emprestado um titular (Key ou Regular starter) e o dono recusa, o jogador perde esta felicidade no contrato. Infeliz, ele fica mais perto de pedir para sair, e o mercado se mexe. 0 = nada acontece, como no original. Hoje é raro (6 casos em duas temporadas de teste), porque o clube maior quase nunca pede um titular emprestado: o número vale para quando isso acontecer mais.

Valores: de 0 a 200 (inteiro). Padrão: `30`.

### Quanto maior o clube que pede — `loan_unhappiness_gap`

Quanto maior, em reputação, o clube que pede precisa ser para o titular se chatear com a recusa. Com 1.000, o titular de um clube de 6.000 se chateia com um pedido de um clube de 7.000 ou mais.

Valores: de 0 a 10000 (inteiro). Padrão: `1000`.

### Trava da verba por nação — `budget_caps`

No jogo original, a verba de transferências de algumas nações é comprimida: Alemanha, França, Escócia e Holanda só usam 25% do que passa de 17,5 milhões; Brasil, os nórdicos e outros, só uma parte acima de 2,5 milhões. Inglaterra, Espanha e Itália não têm freio. Sem freio, todo clube usa a verba inteira, como os ingleses. Nas carreiras de teste os clubes ricos alemães e franceses gastaram mais, e as finanças não mudaram.

Valores: `original` (Com o freio por nação (original)), `off` (Sem freio: toda nação como a Inglaterra). Padrão: `off`.

## Tela, save e pasta

O save, a instalação, a tela e o CD. Estes ajustes não mudam as regras do jogo: só como ele grava, onde procura os arquivos e como desenha.

- **Sobrescrever as mudanças do exe**: quando o exe já tem uma alteração (do NickPatcher, do Regen Tweak) no mesmo ponto de um ajuste, o normal é ficar com a do exe. Ligado, vale a desta DLL, e aquela opção do exe deixa de valer.
- **SetupReg**: o programa que grava no registro do Windows onde o jogo está instalado. Com a pasta portátil, o jogo não precisa dele.

### Save acima de 2 GB — `save_over_2gb`

Permite gravar e carregar saves acima de 2 GB (até 4 GB). Ligue se o seu save é grande (muitas ligas, carreira longa) ou se o jogo dá erro ao carregar. Desligado, um save acima de 2 GB não carrega. Não muda nada na carreira.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Pasta portátil (sem SetupReg) — `portable_folder`

O jogo usa a pasta onde está o exe, sem precisar do SetupReg nem do registro do Windows. Útil para ter várias instalações lado a lado ou uma cópia num pendrive. Nada é gravado no registro.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Abrir mais de um jogo ao mesmo tempo — `multiple_instances`

Deixa abrir mais de um jogo ao mesmo tempo, desde que cada um esteja na sua pasta (por exemplo, o 3.9.68 e o CLZ, ou duas carreiras em duas cópias). O jogo tem uma trava que só deixa uma cópia aberta; com esta opção, a trava vale por pasta. Dois jogos da mesma pasta continuam barrados, porque usariam os mesmos arquivos temporários e o mesmo save. Ligue também a pasta portátil, para cada cópia usar a própria pasta. Cada jogo aberto ocupa a memória dele.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Tirar a marca de administrador da NickDLL — `clear_admin_flag`

Só para quem usa a NickDLL (CLZ e outros pacotes do NickPatcher): ela marca o exe para rodar como administrador a cada abertura. Esta opção tira essa marca e o modo Windows 95 que vem junto (com ele, o CLZ com o clz.dll abre em tela branca e trava). Vale a partir da abertura seguinte. Atenção: o CLZ 2026 V6.1 sem o clz.dll cai ao criar a carreira sem o modo Windows 95; nesse pacote, deixe desligado. Deixe desligado também se você marcou isso de propósito.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Sobrescrever as mudanças do exe — `override_exe_changes`

Quando o seu exe já tem uma modificação no mesmo ponto de um ajuste (o Regen Tweak, as idades do NickPatcher), o normal é ficar com a do exe. Ligado, os ajustes desta DLL substituem essas modificações. Use só se você quer as regras desta DLL no lugar das do seu pacote.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Vídeo — `video`

Janela: o jogo desenha numa janela comum. O Print Screen e os gravadores de tela funcionam, a janela muda de tamanho com escala nítida, e o Windows nunca troca de resolução (sem piscar no Alt+Tab). Original: o DirectDraw do Windows, como sempre.

Valores: `original` (DirectDraw do Windows), `window` (Janela do projeto (Print Screen, escala)). Padrão: `original`.

### Resolução — `resolution`

1920×1080: as telas do jogo em 1920×1080, aplicado em memória (o exe não é alterado). Liga o vídeo em janela junto e evita o erro do relatório de partidas antigas. Se o exe ou a NickDLL já têm resolução própria, fica com a deles.

Valores: `original` (A do exe), `1080` (1920×1080). Padrão: `original`.

### Sem o CD — `no_cd`

O jogo roda sem o CD. Se você já usa um NoCD (a LaMOHatesCD do CLZ, um exe sem CD), fica com ele.

Valores: `1` liga, `0` desliga. Padrão: `0`.

### Proteção do elenco (jogador repetido) — `squad_guard`

Corrige um defeito do jogo: ele pode pôr no elenco um jogador que já está lá (visto ao mandar jogadores entre o clube e o time B). As cópias se acumulam até a escalação automática colocar o mesmo jogador em duas posições e mostrar a caixa "match_man.cpp 1225". A proteção apaga a cópia repetida na hora, antes de cada escalação e ao carregar um save (limpa também saves antigos). Cada cópia apagada vai para o tweaks.log.

Valores: `1` liga, `0` desliga. Padrão: `1`.

### Proteção da narração (lance sem texto) — `match_text_guard`

Contorna uma queda do jogo vista uma vez numa partida do CLZ: um lance da narração sem texto fechava o jogo. Com a proteção, o lance aparece como uma linha vazia e a partida segue; o tweaks.log anota o número do lance.

Valores: `1` liga, `0` desliga. Padrão: `1`.

## tweaks.log

O tweaks.log é o diário da DLL: o exe que ela encontrou, o que cada ajuste fez e, com o registro ligado, cada jovem e o clube dele. É o arquivo para mandar quando algo der errado.

### Registro (tweaks.log) — `log`

Grava o tweaks.log ao lado do exe: o que cada ajuste fez, cada jovem e o clube, cada fornada, as caixas de erro e, todo julho, o retrato da população. É pequeno e é o que precisamos quando algo dá errado: mande-o junto com o relato. Ligado por padrão; desligado, só as linhas da partida.

Valores: `1` liga, `0` desliga. Padrão: `1`.

## De quem é cada regen

De quem é cada regen. O jogo não guarda isso em lugar nenhum: com a opção ligada, a DLL anota cada regen que nasce, de quem ele herdou a vaga e de quem herdou a ficha de jogador, num arquivo regen_origins.csv ao lado do exe. Aqui você busca nesse histórico.

- **Vaga**: a pessoa aposentada que o jogo reaproveita para o regen: dela vêm o id e a personalidade. O nome, a idade e a nação mudam.
- **Ficha de jogador**: a ficha de outro aposentado, guardada numa reserva: dela vêm o PA, as posições, os pés e os atributos. É o "de quem é" o regen: o regen do Ronaldo é quem recebe a ficha do Ronaldo.
- **regen_origins.csv**: o histórico, ao lado do exe: uma linha por regen, separada por ponto e vírgula. Abre no Excel com dois cliques e no Bloco de Notas. Para compartilhar, mande o arquivo.
- **X.regens**: ao gravar o jogo, a DLL grava ao lado do save (X.sav) os donos das fichas que ainda estão na reserva, e o lê ao carregar. Copie o save e o .regens juntos. Se o .regens não for dessa gravação (o save regravado com o registro desligado, ou um .regens de outro save), a DLL o ignora, para não dar dono errado.

### Registrar de quem é cada regen — `regen_origins`

Grava no regen_origins.csv, ao lado do exe, cada regen que nasce: o nome, a idade, a posição, o PA, o CA e o clube que ganhou a disputa (ou "sem clube"), e de quem ele herdou: a vaga (o id e a personalidade) e a ficha de jogador (o PA, as posições e os atributos), com o nome, a idade, o CA e o PA do dono no momento da aposentadoria. Cada linha leva a data do jogo, a data do computador e a carreira (o save). Assim você acha "o regen do Ronaldo". O jogo não guarda isso em lugar nenhum: só os regens criados com esta opção ligada ficam registrados. O arquivo abre no Excel com dois cliques (UTF-8, colunas separadas por ponto e vírgula; num Excel em inglês, use Dados > De Texto/CSV). Ao gravar o jogo, a DLL grava ao lado do save um X.regens com os donos das fichas que ainda vão virar regen; ao carregar, ela o lê. Copie os dois juntos: sem o .regens, alguns dos primeiros regens depois da carga podem sair com o dono desconhecido.

Valores: `1` liga, `0` desliga. Padrão: `0`.

