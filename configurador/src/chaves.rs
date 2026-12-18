//! As chaves do `tweaks.cfg` (docs/CONFIGURADOR.md §3): o controle, a faixa e o padrão da DLL sem a linha (`PADRAO` em
//! `src/regras.rs`). As faixas que o código não limita são as propostas do projeto.

pub enum Tipo {
    /// Interruptor: grava "1" ou "0" (a DLL liga só com "1"; `log` com qualquer número ≠ 0).
    Liga,
    /// Seletor: (valor gravado, rótulo pt, rótulo en); o primeiro é o original.
    Escolha(&'static [(&'static str, &'static str, &'static str)]),
    /// Número: (mínimo e máximo do campo, faixa da barra, inteiro).
    Numero { min: f64, max: f64, barra: (f64, f64), inteiro: bool },
}

pub struct Chave {
    pub nome: &'static str,
    pub aba: Aba,
    pub tipo: Tipo,
    /// O valor da DLL sem a linha.
    pub padrao: &'static str,
    pub rotulo: (&'static str, &'static str),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Aba {
    Inicio,
    Jogo,
    Idades,
    Inativos,
    Disputa,
    Cinzentos,
    Emprestimos,
    Fornada,
    Nomes,
    Publico,
    Registro,
    Cfg,
    Log,
}

/// O menu da esquerda, na ordem: (aba, nome pt, nome en, grupo pt, grupo en); o grupo vazio não tem título. Os grupos
/// (03/11, Lucas): o que muda a carreira, o que só registra, a instalação e os arquivos.
pub const ABAS: [(Aba, &str, &str, &str, &str); 13] = [
    (Aba::Inicio, "Início", "Start", "", ""),
    (Aba::Fornada, "Fornada de regens", "Youth intake", "Regens", "Regens"),
    (Aba::Idades, "Idades dos regens", "Regen ages", "Regens", "Regens"),
    (Aba::Disputa, "Disputa dos clubes", "Clubs' contest", "Regens", "Regens"),
    (Aba::Nomes, "Nomes dos regens", "Regen names", "Regens", "Regens"),
    (Aba::Publico, "Público e estádio", "Attendance & stadium", "Carreira", "Career"),
    (Aba::Inativos, "Aposentadoria", "Retirement", "Carreira", "Career"),
    (Aba::Cinzentos, "Jogadores cinzentos", "Grey players", "Carreira", "Career"),
    (Aba::Emprestimos, "Empréstimos e trava", "Loans & budget brake", "Carreira", "Career"),
    (Aba::Jogo, "Tela, save e pasta", "Screen, save, folder", "Instalação", "Install"),
    (Aba::Cfg, "tweaks.cfg", "tweaks.cfg", "Arquivos e registros", "Files and records"),
    (Aba::Log, "tweaks.log", "tweaks.log", "Arquivos e registros", "Files and records"),
    (Aba::Registro, "De quem é cada regen", "Regen origins", "Arquivos e registros", "Files and records"),
];

const fn num(min: f64, max: f64, b0: f64, b1: f64, inteiro: bool) -> Tipo {
    Tipo::Numero { min, max, barra: (b0, b1), inteiro }
}

const INF: f64 = 1e9;

pub const CHAVES: &[Chave] = &[
    Chave { nome: "save_over_2gb", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "0", rotulo: ("Save acima de 2 GB", "Saves above 2 GB") },
    Chave { nome: "portable_folder", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "0", rotulo: ("Pasta portátil (sem SetupReg)", "Portable folder (no SetupReg)") },
    Chave { nome: "multiple_instances", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "0", rotulo: ("Abrir mais de um jogo ao mesmo tempo", "Open more than one game at a time") },
    Chave { nome: "clear_admin_flag", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "0", rotulo: ("Tirar a marca de administrador da NickDLL", "Clear NickDLL's admin flag") },
    Chave { nome: "override_exe_changes", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "0", rotulo: ("Sobrescrever as mudanças do exe", "Override the exe's changes") },
    Chave { nome: "video", aba: Aba::Jogo, tipo: Tipo::Escolha(&[("original", "DirectDraw do Windows", "Windows DirectDraw"), ("window", "Janela do projeto (Print Screen, escala)", "Project window (Print Screen, scaling)")]), padrao: "original", rotulo: ("Vídeo", "Video") },
    Chave { nome: "resolution", aba: Aba::Jogo, tipo: Tipo::Escolha(&[("original", "A do exe", "The exe's"), ("1080", "1920×1080", "1920×1080")]), padrao: "original", rotulo: ("Resolução", "Resolution") },
    Chave { nome: "no_cd", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "0", rotulo: ("Sem o CD", "No CD") },
    Chave { nome: "ages", aba: Aba::Idades, tipo: Tipo::Escolha(&[("original", "Original", "Original"), ("custom", "Tabela", "Table")]), padrao: "original", rotulo: ("Idades dos regens", "Regen ages") },
    Chave { nome: "younger_from_age", aba: Aba::Idades, tipo: num(0.0, 126.0, 14.0, 35.0, true), padrao: "22", rotulo: ("Mais novos: a partir de", "Younger: from age") },
    Chave { nome: "younger_by", aba: Aba::Idades, tipo: num(0.0, 126.0, 0.0, 15.0, true), padrao: "0", rotulo: ("Mais novos: anos a menos", "Younger: years less") },
    Chave { nome: "ages_out_of_game", aba: Aba::Idades, tipo: Tipo::Escolha(&[("original", "Sorteio original", "Original draw"), ("table", "A tabela também", "The table too")]), padrao: "original", rotulo: ("Nações fora do jogo", "Nations not in the game") },
    Chave { nome: "ca_cap_skip", aba: Aba::Idades, tipo: num(0.0, 100.0, 0.0, 5.0, false), padrao: "0.5", rotulo: ("Jovens sem o teto do CA (%)", "Youngsters without the CA cap (%)") },
    Chave { nome: "regen_ca_min", aba: Aba::Idades, tipo: num(0.0, 200.0, 0.0, 120.0, true), padrao: "0", rotulo: ("CA mínimo do regen ao nascer", "Regen's minimum CA at birth") },
    Chave { nome: "contest_max_age", aba: Aba::Idades, tipo: num(0.0, 126.0, 14.0, 25.0, true), padrao: "18", rotulo: ("Idade máxima da disputa", "Contest max age") },
    Chave { nome: "unattached", aba: Aba::Idades, tipo: Tipo::Escolha(&[("original", "Original", "Original"), ("only_if_no_room", "Sem clube só sem vaga", "Clubless only without room")]), padrao: "original", rotulo: ("Quem vai à disputa", "Who goes to the contest") },
    Chave { nome: "retire_idle_players", aba: Aba::Inativos, tipo: Tipo::Liga, padrao: "0", rotulo: ("Aposentar os inativos", "Retire idle players") },
    Chave { nome: "idle_days", aba: Aba::Inativos, tipo: num(0.0, INF, 0.0, 730.0, true), padrao: "180", rotulo: ("Dias sem clube", "Days without a club") },
    Chave { nome: "idle_min_age", aba: Aba::Inativos, tipo: num(0.0, 126.0, 16.0, 40.0, true), padrao: "28", rotulo: ("Idade mínima", "Minimum age") },
    Chave { nome: "idle_rep", aba: Aba::Inativos, tipo: num(0.0, INF, 0.0, 10000.0, false), padrao: "1500", rotulo: ("Reputação-limite", "Reputation threshold") },
    Chave { nome: "idle_rep_per_year", aba: Aba::Inativos, tipo: num(0.0, INF, 0.0, 2000.0, false), padrao: "250", rotulo: ("A mais por ano de idade", "More per year of age") },
    Chave { nome: "free_development", aba: Aba::Inativos, tipo: Tipo::Escolha(&[("original", "Original (redistribuição diária)", "Original (daily redistribution)"), ("balanced", "Equilibrada (total do mundo igual)", "Balanced (same world total)"), ("free", "Livre (o mundo fica mais forte)", "Free (the world gets stronger)")]), padrao: "original", rotulo: ("Evolução do CA", "Ability development") },
    Chave { nome: "professional_status", aba: Aba::Inativos, tipo: Tipo::Escolha(&[("original", "Original (regras fixas de alguns países)", "Original (fixed rules in some countries)"), ("league", "Pela divisão (quem entra numa divisão forte)", "By division (joining a strong division)")]), padrao: "original", rotulo: ("Clubes que viram profissionais", "Clubs turning professional") },
    Chave { nome: "professional_league_reputation", aba: Aba::Inativos, tipo: num(1.0, 20.0, 1.0, 20.0, true), padrao: "9", rotulo: ("Profissional a partir da reputação da divisão", "Professional from division reputation") },
    Chave { nome: "semi_professional_league_reputation", aba: Aba::Inativos, tipo: num(1.0, 20.0, 1.0, 20.0, true), padrao: "5", rotulo: ("Semiprofissional a partir da reputação da divisão", "Semi-professional from division reputation") },
    Chave { nome: "professional_club_reputation", aba: Aba::Inativos, tipo: num(0.0, 10000.0, 0.0, 10000.0, true), padrao: "0", rotulo: ("Profissional a partir da reputação do clube", "Professional from club reputation") },
    Chave { nome: "semi_professional_club_reputation", aba: Aba::Inativos, tipo: num(0.0, 10000.0, 0.0, 10000.0, true), padrao: "0", rotulo: ("Semiprofissional a partir da reputação do clube", "Semi-professional from club reputation") },
    Chave { nome: "professional_status_down", aba: Aba::Inativos, tipo: Tipo::Escolha(&[("original", "Original (regras fixas de alguns países)", "Original (fixed rules in some countries)"), ("keep", "Nunca desce", "Never goes down"), ("league", "Pela divisão (quem cai para uma divisão fraca)", "By division (dropping to a weak division)")]), padrao: "original", rotulo: ("Clubes que deixam de ser profissionais", "Clubs losing professional status") },
    Chave { nome: "professional_status_grace", aba: Aba::Inativos, tipo: num(0.0, 50.0, 0.0, 10.0, true), padrao: "0", rotulo: ("Temporadas de carência na divisão fraca", "Grace seasons in the weak division") },
    Chave { nome: "protect_young_unemployed", aba: Aba::Inativos, tipo: num(0.0, 126.0, 0.0, 30.0, true), padrao: "0", rotulo: ("Proteger os jovens: menores de", "Protect the young: under") },
    Chave { nome: "rule", aba: Aba::Disputa, tipo: Tipo::Escolha(&[("original", "Original", "Original"), ("new", "Sorteio proporcional", "Proportional draw")]), padrao: "original", rotulo: ("A disputa dos clubes", "The clubs' contest") },
    Chave { nome: "target_k", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 100.0, false), padrao: "50", rotulo: ("Alvo: reputação por ponto de PA", "Target: reputation per PA point") },
    Chave { nome: "target_ca", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 1.0, false), padrao: "0", rotulo: ("Alvo: potencial ou o que já sabe", "Target: potential or current ability") },
    Chave { nome: "sigma", aba: Aba::Disputa, tipo: num(1.0, INF, 100.0, 10000.0, false), padrao: "2500", rotulo: ("Largura acima do alvo", "Width above the target") },
    Chave { nome: "sigma_below", aba: Aba::Disputa, tipo: num(0.0, INF, 0.0, 10000.0, false), padrao: "1200", rotulo: ("Largura abaixo do alvo", "Width below the target") },
    Chave { nome: "level_floor", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 0.05, false), padrao: "0.002", rotulo: ("Piso do nível", "Level floor") },
    Chave { nome: "facilities_base", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 2.0, false), padrao: "0.4", rotulo: ("Instalações: base", "Facilities: base") },
    Chave { nome: "facilities_k", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 0.2, false), padrao: "0.06", rotulo: ("Instalações: por ponto de Training", "Facilities: per Training point") },
    Chave { nome: "staff_min", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 2.0, false), padrao: "0.8", rotulo: ("Comissão: o pior", "Staff: the worst") },
    Chave { nome: "staff_max", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 2.0, false), padrao: "1.2", rotulo: ("Comissão: o melhor", "Staff: the best") },
    Chave { nome: "squad_limit", aba: Aba::Disputa, tipo: num(1.0, 50.0, 20.0, 50.0, false), padrao: "48", rotulo: ("Elenco: teto", "Squad limit") },
    Chave { nome: "squad_exp", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 3.0, false), padrao: "0.5", rotulo: ("Quanto pesa a vaga no elenco", "How much squad room counts") },
    Chave { nome: "season_cap", aba: Aba::Disputa, tipo: num(-INF, INF, 0.0, 10.0, false), padrao: "2", rotulo: ("Máximo de jovens por clube por ano", "Most youngsters per club per year") },
    Chave { nome: "surprise", aba: Aba::Disputa, tipo: num(0.0, 100.0, 0.0, 50.0, false), padrao: "15", rotulo: ("Surpresa (%)", "Surprise (%)") },
    Chave { nome: "outside_competitions", aba: Aba::Disputa, tipo: num(0.0, 1.0, 0.0, 1.0, false), padrao: "1", rotulo: ("Clubes de divisões que não rodam", "Clubs in divisions not running") },
    Chave { nome: "temperature", aba: Aba::Disputa, tipo: num(-INF, INF, 0.25, 3.0, false), padrao: "1", rotulo: ("Diferença entre os clubes (temperatura)", "Difference between clubs (temperature)") },
    Chave { nome: "regen_names", aba: Aba::Nomes, tipo: Tipo::Escolha(&[("original", "Original (só acima de 100 nomes)", "Original (only above 100 names)"), ("own", "Os da própria nação", "The nation's own")]), padrao: "original", rotulo: ("Os nomes das pessoas novas", "New people's names") },
    Chave { nome: "regen_names_min", aba: Aba::Nomes, tipo: num(1.0, 101.0, 1.0, 100.0, true), padrao: "20", rotulo: ("Nomes próprios a partir de", "Own names from") },
    Chave { nome: "grey_players", aba: Aba::Cinzentos, tipo: Tipo::Escolha(&[("original", "Original (a conta do jogo)", "Original (the game's formula)"), ("squad", "No nível do clube", "At the club's level")]), padrao: "original", rotulo: ("O nível dos cinzentos", "The grey players' level") },
    Chave { nome: "grey_players_spread", aba: Aba::Cinzentos, tipo: num(0.0, 100.0, 0.0, 50.0, true), padrao: "10", rotulo: ("Variação em volta do nível", "Variation around the level") },
    Chave { nome: "grey_players_template", aba: Aba::Cinzentos, tipo: Tipo::Escolha(&[("original", "Original (de qualquer nível)", "Original (from any level)"), ("level", "Do nível do cinzento", "At the grey player's level")]), padrao: "original", rotulo: ("Os atributos dos cinzentos", "The grey players' attributes") },
    Chave { nome: "grey_players_surprise", aba: Aba::Cinzentos, tipo: num(0.0, 100.0, 0.0, 30.0, true), padrao: "2", rotulo: ("Surpresa (%)", "Surprise (%)") },
    Chave { nome: "grey_players_surprise_min", aba: Aba::Cinzentos, tipo: num(0.0, 200.0, 0.0, 60.0, true), padrao: "15", rotulo: ("Surpresa: a partir de (CA acima do nível)", "Surprise: from (CA above the level)") },
    Chave { nome: "grey_players_surprise_max", aba: Aba::Cinzentos, tipo: num(0.0, 200.0, 0.0, 80.0, true), padrao: "35", rotulo: ("Surpresa: até (CA acima do nível)", "Surprise: up to (CA above the level)") },
    Chave { nome: "grey_players_names", aba: Aba::Cinzentos, tipo: Tipo::Escolha(&[("original", "Original (nome e sobrenome do banco)", "Original (first and second name from the database)"), ("nickname", "Apelido de uma palavra", "One-word nickname")]), padrao: "original", rotulo: ("O nome dos cinzentos", "The grey players' names") },
    Chave { nome: "grey_signing", aba: Aba::Cinzentos, tipo: Tipo::Liga, padrao: "0", rotulo: ("Efetivar os cinzentos do seu clube", "Make your club's grey players permanent") },
    Chave { nome: "grey_signing_months", aba: Aba::Cinzentos, tipo: num(1.0, 60.0, 1.0, 36.0, true), padrao: "12", rotulo: ("Contrato do efetivado (meses)", "Contract of the player made permanent (months)") },
    Chave { nome: "grey_signing_per_week", aba: Aba::Cinzentos, tipo: num(0.0, 50.0, 0.0, 10.0, true), padrao: "0", rotulo: ("Efetivações por semana (0 = sem limite)", "Made permanent per week (0 = no limit)") },
    Chave { nome: "grey_signing_level", aba: Aba::Cinzentos, tipo: Tipo::Escolha(&[("squad", "No nível do elenco", "At the squad's level"), ("age", "Abaixo do nível pela idade (promessa)", "Below the level by age (a prospect)")]), padrao: "squad", rotulo: ("O nível do efetivado", "The level of a player made permanent") },
    Chave { nome: "grey_signing_wage", aba: Aba::Cinzentos, tipo: num(10.0, 300.0, 25.0, 200.0, true), padrao: "100", rotulo: ("Salário do efetivado (% da mediana do elenco)", "Wage of the player made permanent (% of the squad's median)") },
    Chave { nome: "manage_any_team", aba: Aba::Cinzentos, tipo: Tipo::Liga, padrao: "0", rotulo: ("Assumir qualquer seleção (com cinzentos)", "Manage any national team (with grey players)") },
    Chave { nome: "national_team_jobs", aba: Aba::Cinzentos, tipo: Tipo::Liga, padrao: "0", rotulo: ("Vagas de técnico em todas as seleções", "Manager jobs at every national team") },
    Chave { nome: "manager_offers", aba: Aba::Cinzentos, tipo: Tipo::Liga, padrao: "0", rotulo: ("Propostas de emprego pelo mérito (experimental)", "Job offers on merit (experimental)") },
    Chave { nome: "intake", aba: Aba::Fornada, tipo: Tipo::Escolha(&[("0", "Desligada (regens ao longo da temporada)", "Off (regens through the season)"), ("1", "Ligada (só numa carreira nova)", "On (new career only)")]), padrao: "0", rotulo: ("Fornada", "Intake") },
    Chave { nome: "intake_per_club", aba: Aba::Fornada, tipo: num(1.0, 20.0, 1.0, 10.0, true), padrao: "3", rotulo: ("Regens por clube em cada fornada", "Regens per club per intake") },
    Chave { nome: "intake_day", aba: Aba::Fornada, tipo: Tipo::Escolha(&[("season_end", "Fim da temporada de cada nação", "Each nation's season end"), ("181", "1º de julho (dia 181), para todos", "1 July (day 181), for everyone"), ("0", "1º de janeiro (dia 0), para todos", "1 January (day 0), for everyone")]), padrao: "season_end", rotulo: ("Dia da fornada", "Intake day") },
    Chave { nome: "intake_clubs", aba: Aba::Fornada, tipo: Tipo::Escolha(&[("playable", "Ligas jogáveis", "Playable leagues"), ("selected", "Também as ligas de fundo", "Background leagues too")]), padrao: "playable", rotulo: ("Clubes que recebem", "Clubs that get them") },
    Chave { nome: "retire_day", aba: Aba::Fornada, tipo: Tipo::Escolha(&[("original", "Datas do próprio jogo", "The game's own dates"), ("174", "24 de junho (dia 174, uma semana antes do 1º de julho)", "24 June (day 174, a week before 1 July)"), ("212", "1º de agosto (dia 212, depois das Copas e da Copa América)", "1 August (day 212, after the World Cup and Copa América)"), ("358", "24 de dezembro (dia 358)", "24 December (day 358)")]), padrao: "original", rotulo: ("Dia das aposentadorias", "Retirement day") },
    Chave { nome: "intake_news", aba: Aba::Fornada, tipo: Tipo::Escolha(&[("1", "Mensagem na caixa de entrada", "Inbox message"), ("0", "Sem mensagem", "No message")]), padrao: "1", rotulo: ("Mensagem da fornada", "Intake message") },
    Chave { nome: "intake_news_numbers", aba: Aba::Fornada, tipo: Tipo::Escolha(&[("0", "Só o parecer do treinador", "Only the coach's view"), ("1", "Parecer, CA e PA", "View, CA and PA")]), padrao: "0", rotulo: ("Na mensagem", "In the message") },
    Chave { nome: "attendance", aba: Aba::Publico, tipo: Tipo::Escolha(&[("off", "Desligado (o jogo original)", "Off (the original game)"), ("on", "Ligado (a nossa regra)", "On (our rule)")]), padrao: "on", rotulo: ("Público", "Attendance") },
    Chave { nome: "attendance_toward_real", aba: Aba::Publico, tipo: num(0.0, 100.0, 0.0, 100.0, true), padrao: "50", rotulo: ("Quanto a média anda até o público real", "How far the average moves to the real crowd") },
    Chave { nome: "attendance_per_place", aba: Aba::Publico, tipo: num(0.0, 20.0, 0.0, 10.0, false), padrao: "3", rotulo: ("Quanto vale cada posição", "How much each place is worth") },
    Chave { nome: "tradition_per_place", aba: Aba::Publico, tipo: num(0.0, 50.0, 0.0, 10.0, false), padrao: "2.5", rotulo: ("A torcida histórica que volta, por posição", "Historical crowd coming back, per place") },
    Chave { nome: "attendance_floor", aba: Aba::Publico, tipo: Tipo::Escolha(&[("off", "Desligado", "Off"), ("on", "Ligado", "On")]), padrao: "on", rotulo: ("Piso do jogo original", "The original game's floor") },
    Chave { nome: "attendance_cap_weak", aba: Aba::Publico, tipo: num(0.0, 1e6, 0.0, 10000.0, true), padrao: "0", rotulo: ("Teto: divisões fracas (nível até 7)", "Cap: weak divisions (level up to 7)") },
    Chave { nome: "attendance_cap_mid", aba: Aba::Publico, tipo: num(0.0, 1e6, 0.0, 10000.0, true), padrao: "0", rotulo: ("Teto: divisões médias (nível 8 a 12)", "Cap: middle divisions (level 8 to 12)") },
    Chave { nome: "attendance_cap_strong", aba: Aba::Publico, tipo: num(0.0, 1e6, 0.0, 10000.0, true), padrao: "0", rotulo: ("Teto: divisões fortes (nível 13 ou mais)", "Cap: strong divisions (level 13 or more)") },
    Chave { nome: "weak_league_limit", aba: Aba::Publico, tipo: num(0.0, 1e6, 0.0, 5000.0, true), padrao: "0", rotulo: ("Corte nas divisões de nível até 4", "Cut in divisions of level up to 4") },
    Chave { nome: "weak_league_keep", aba: Aba::Publico, tipo: num(0.0, 100.0, 0.0, 100.0, true), padrao: "20", rotulo: ("O que fica acima do corte", "What stays above the cut") },
    Chave { nome: "attendance_record", aba: Aba::Publico, tipo: Tipo::Escolha(&[("fixed", "O do banco (só título ou acesso o sobem)", "The database's (only a title or promotion raises it)"), ("real", "O maior público que de fato veio", "The largest crowd that really came")]), padrao: "real", rotulo: ("Recorde do clube", "The club's record") },
    Chave { nome: "pent_up_demand", aba: Aba::Publico, tipo: num(0.0, 100.0, 0.0, 50.0, false), padrao: "10", rotulo: ("Gente de fora que vira recorde", "People left out becoming a record") },
    Chave { nome: "knockout_ceiling", aba: Aba::Publico, tipo: Tipo::Escolha(&[("record", "O recorde do clube (como num jogo comum)", "The club's record (as in an ordinary match)"), ("stadium", "Só o estádio", "Only the stadium")]), padrao: "stadium", rotulo: ("Teto do mata-mata", "Knockout ceiling") },
    Chave { nome: "title_race", aba: Aba::Publico, tipo: Tipo::Escolha(&[("off", "Desligado", "Off"), ("on", "Ligado", "On")]), padrao: "on", rotulo: ("Jogo grande pela tabela", "Big match by the table") },
    Chave { nome: "title_race_max", aba: Aba::Publico, tipo: num(0.0, 300.0, 0.0, 150.0, true), padrao: "50", rotulo: ("A mais na última rodada", "More in the last round") },
    Chave { nome: "title_race_top2", aba: Aba::Publico, tipo: num(0.0, 300.0, 0.0, 100.0, true), padrao: "25", rotulo: ("A mais num 1º × 2º", "More in a 1st v 2nd") },
    Chave { nome: "stadium", aba: Aba::Publico, tipo: Tipo::Escolha(&[("off", "Desligado (o jogo original)", "Off (the original game)"), ("on", "Ligado (a nossa regra)", "On (our rule)")]), padrao: "on", rotulo: ("Estádio", "Stadium") },
    Chave { nome: "stadium_seating_growth", aba: Aba::Publico, tipo: Tipo::Escolha(&[("on", "Cresce sozinho, mesmo vazio (original)", "Grows on its own, even empty (original)"), ("off", "Não cresce sozinho", "Doesn't grow on its own")]), padrao: "off", rotulo: ("Lugares sentados somam na capacidade", "Seats add to the capacity") },
    Chave { nome: "stadium_shrink", aba: Aba::Publico, tipo: Tipo::Escolha(&[("on", "Encolhe na crise (original)", "Shrinks in a crisis (original)"), ("off", "Não encolhe", "Doesn't shrink")]), padrao: "on", rotulo: ("Arquibancada fechada na crise financeira", "Stand closed in a financial crisis") },
    Chave { nome: "stadium_reputation_trigger", aba: Aba::Publico, tipo: Tipo::Escolha(&[("on", "Amplia só pela reputação (original)", "Expands on reputation alone (original)"), ("off", "Só por ocupação", "Only by occupancy")]), padrao: "off", rotulo: ("Ampliar pela reputação", "Expand by reputation") },
    Chave { nome: "stadium_occupancy_min", aba: Aba::Publico, tipo: num(10.0, 100.0, 50.0, 100.0, true), padrao: "92", rotulo: ("Ocupação para a temporada contar como cheia", "Occupancy for a season to count as full") },
    Chave { nome: "stadium_full_seasons", aba: Aba::Publico, tipo: num(1.0, 10.0, 1.0, 10.0, true), padrao: "2", rotulo: ("Temporadas cheias seguidas para poder ampliar", "Full seasons in a row to be able to expand") },
    Chave { nome: "stadium_occupancy", aba: Aba::Publico, tipo: Tipo::Escolha(&[("league", "Só os jogos da liga (original)", "League matches only (original)"), ("all", "Todos os jogos em casa", "Every home match")]), padrao: "all", rotulo: ("O que conta na ocupação", "What counts for occupancy") },
    Chave { nome: "stadium_reserve", aba: Aba::Publico, tipo: num(0.0, 1e10, 0.0, 50_000_000.0, true), padrao: "5250000", rotulo: ("Reserva de caixa que a obra não toca", "Cash reserve the build won't touch") },
    Chave { nome: "stadium_size", aba: Aba::Publico, tipo: Tipo::Escolha(&[("original", "O tamanho fixo do jogo", "The game's fixed size"), ("demand", "O que a demanda medida pede", "What the measured demand asks for")]), padrao: "demand", rotulo: ("Tamanho da obra", "Size of the build") },
    Chave { nome: "stadium_seat_cost", aba: Aba::Publico, tipo: Tipo::Escolha(&[("original", "O do jogo (uns 100 por lugar)", "The game's (about 100 a place)"), ("auto", "Automático, pelo caixa do banco", "Automatic, by the database's money")]), padrao: "auto", rotulo: ("Custo por lugar novo", "Cost per new place") },
    Chave { nome: "stadium_ceiling_zero", aba: Aba::Publico, tipo: Tipo::Escolha(&[("original", "Sobe 1.500 por ano (original)", "Rises 1,500 a year (original)"), ("demand", "Pela demanda medida", "By the measured demand")]), padrao: "demand", rotulo: ("Estádio sem teto no banco", "Stadium with no ceiling in the database") },
    Chave { nome: "stadium_max", aba: Aba::Publico, tipo: num(1000.0, 1e7, 30000.0, 200000.0, true), padrao: "125000", rotulo: ("Maior estádio que ainda amplia", "Largest stadium that still expands") },
    Chave { nome: "loans", aba: Aba::Emprestimos, tipo: Tipo::Escolha(&[("off", "Desligado (o jogo original)", "Off (the original game)"), ("on", "Ligado (a nossa regra)", "On (our rule)")]), padrao: "on", rotulo: ("Empréstimos", "Loans") },
    Chave { nome: "loan_youth_age", aba: Aba::Emprestimos, tipo: num(15.0, 30.0, 17.0, 25.0, true), padrao: "21", rotulo: ("Jovem até", "Youngster up to") },
    Chave { nome: "loan_youth_top", aba: Aba::Emprestimos, tipo: num(1.0, 11.0, 1.0, 5.0, true), padrao: "2", rotulo: ("O jovem vai para onde seria até o", "A youngster goes where he'd be up to") },
    Chave { nome: "loan_others_top", aba: Aba::Emprestimos, tipo: num(1.0, 11.0, 1.0, 5.0, true), padrao: "2", rotulo: ("Os outros vão para onde seriam até o", "Others go where they'd be up to") },
    Chave { nome: "loan_training_margin", aba: Aba::Emprestimos, tipo: num(-20.0, 20.0, -5.0, 10.0, true), padrao: "3", rotulo: ("Treino do destino: até quanto pior", "Destination's Training: how much worse") },
    Chave { nome: "loan_cover_regular", aba: Aba::Emprestimos, tipo: num(0.0, 10.0, 0.0, 5.0, true), padrao: "2", rotulo: ("Cobertura para emprestar um titular", "Cover to lend a Regular starter") },
    Chave { nome: "loan_cover_backup", aba: Aba::Emprestimos, tipo: num(0.0, 10.0, 0.0, 5.0, true), padrao: "1", rotulo: ("Cobertura para emprestar rotação e reserva", "Cover to lend rotation and backup") },
    Chave { nome: "loan_cover_ratio", aba: Aba::Emprestimos, tipo: num(0.0, 200.0, 50.0, 120.0, true), padrao: "90", rotulo: ("Quem cobre: CA de ao menos", "Who covers: CA of at least") },
    Chave { nome: "loan_squad_min", aba: Aba::Emprestimos, tipo: num(0.0, 50.0, 0.0, 30.0, true), padrao: "20", rotulo: ("O dono não empresta com até", "The owner doesn't lend with up to") },
    Chave { nome: "loan_request_willingness", aba: Aba::Emprestimos, tipo: num(0.0, 10.0, 1.0, 5.0, false), padrao: "2.75", rotulo: ("Vontade mínima para a IA pedir", "Minimum willingness for the AI to ask") },
    Chave { nome: "loan_requests", aba: Aba::Emprestimos, tipo: num(1.0, 64.0, 1.0, 8.0, true), padrao: "2", rotulo: ("Pedidos de empréstimo da IA", "AI loan requests") },
    Chave { nome: "loan_home", aba: Aba::Emprestimos, tipo: num(0.1, 10.0, 1.0, 4.0, false), padrao: "2", rotulo: ("Vontade de voltar para casa", "Willingness to go back home") },
    Chave { nome: "loan_playing_time", aba: Aba::Emprestimos, tipo: num(0.1, 10.0, 1.0, 3.0, false), padrao: "1.3", rotulo: ("Vontade de ir para onde joga", "Willingness to go where he plays") },
    Chave { nome: "loan_list", aba: Aba::Emprestimos, tipo: Tipo::Escolha(&[("any", "Quem o dono emprestaria", "Whoever the owner would lend"), ("spare", "Só quem sobra no clube", "Only players the club can spare")]), padrao: "any", rotulo: ("Quem entra na lista de empréstimos", "Who goes on the loan list") },
    Chave { nome: "loan_level", aba: Aba::Emprestimos, tipo: num(0.0, 2.0, 0.0, 1.5, false), padrao: "0", rotulo: ("O nível do clube de destino", "The destination club's level") },
    Chave { nome: "loan_listed_willing", aba: Aba::Emprestimos, tipo: Tipo::Liga, padrao: "0", rotulo: ("O listado aceita ir", "A listed player accepts going") },
    Chave { nome: "scout_reputation", aba: Aba::Emprestimos, tipo: num(0.0, 100.0, 0.0, 100.0, true), padrao: "100", rotulo: ("A fama no julgamento dos seus olheiros (%)", "Fame in your scouts' judgement (%)") },
    Chave { nome: "loan_youth_demand", aba: Aba::Emprestimos, tipo: num(0.1, 10.0, 1.0, 5.0, false), padrao: "3", rotulo: ("Procura por jovens", "Demand for youngsters") },
    Chave { nome: "loan_unhappiness", aba: Aba::Emprestimos, tipo: num(0.0, 200.0, 0.0, 100.0, true), padrao: "30", rotulo: ("O titular barrado perde de felicidade", "The blocked starter loses in happiness") },
    Chave { nome: "loan_unhappiness_gap", aba: Aba::Emprestimos, tipo: num(0.0, 10000.0, 0.0, 3000.0, true), padrao: "1000", rotulo: ("Quanto maior o clube que pede", "How much bigger the asking club is") },
    Chave { nome: "budget_caps", aba: Aba::Emprestimos, tipo: Tipo::Escolha(&[("original", "Com o freio por nação (original)", "With the per-nation brake (original)"), ("off", "Sem freio: toda nação como a Inglaterra", "No brake: every nation like England")]), padrao: "off", rotulo: ("Trava da verba por nação", "Per-nation budget brake") },
    Chave { nome: "squad_guard", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "1", rotulo: ("Proteção do elenco (jogador repetido)", "Squad guard (repeated player)") },
    Chave { nome: "match_text_guard", aba: Aba::Jogo, tipo: Tipo::Liga, padrao: "1", rotulo: ("Proteção da narração (lance sem texto)", "Commentary guard (event with no text)") },
    Chave { nome: "regen_origins", aba: Aba::Registro, tipo: Tipo::Liga, padrao: "0", rotulo: ("Registrar de quem é cada regen", "Record where each regen comes from") },
    Chave { nome: "log", aba: Aba::Log, tipo: Tipo::Liga, padrao: "1", rotulo: ("Registro (tweaks.log)", "Log (tweaks.log)") },
];

/// A tabela de idades sem as linhas (`PADRAO.peso_da_idade` e `teto_da_idade`), de 14 a 35.
pub const IDADES_PADRAO: [(f64, i32); 22] = [
    (0.0, 80), (0.0025, 80), (16.67, 80), (29.11, 80), (29.11, 100), (12.44, 110), (12.44, 110), (0.04, -1), (0.04, -1),
    (0.04, -1), (0.04, -1), (0.04, -1), (0.04, -1), (0.0, -1), (0.0, -1), (0.0, -1), (0.0, -1), (0.0, -1), (0.0, -1),
    (0.0, -1), (0.0, -1), (0.0, -1),
];

impl Chave {
    pub fn tipo_nome(&self) -> &'static str {
        match self.tipo { Tipo::Liga => "liga", Tipo::Escolha(_) => "escolha", Tipo::Numero { .. } => "numero" }
    }
}

pub fn chave(nome: &str) -> Option<&'static Chave> {
    CHAVES.iter().find(|c| c.nome == nome)
}

/// Ligado como a DLL entende (`ler_regras`): os interruptores só com "1" (o `log` com qualquer número ≠ 0); os seletores
/// com qualquer valor que não seja o original.
pub fn ligado(nome: &str, valor: &str) -> bool {
    match chave(nome).map(|c| &c.tipo) {
        Some(Tipo::Liga) if nome == "log" => valor.parse::<f64>().is_ok_and(|x| x != 0.0),
        Some(Tipo::Liga) => valor == "1",
        Some(Tipo::Escolha(op)) => op.iter().skip(1).any(|o| o.0 == valor),
        _ => false,
    }
}

/// O interruptor de cada aba no menu: as chaves que ela liga e desliga, com o valor ligado e o desligado (o do jogo
/// original). As abas sem interruptor (Início, Tela, save e pasta, os arquivos) não aparecem aqui.
pub fn mestres(aba: Aba) -> &'static [(&'static str, &'static str, &'static str)] {
    match aba {
        Aba::Fornada => &[("intake", "1", "0")],
        Aba::Idades => &[("ages", "custom", "original"), ("ages_out_of_game", "table", "original"), ("unattached", "only_if_no_room", "original")],
        Aba::Disputa => &[("rule", "new", "original")],
        Aba::Inativos => &[("retire_idle_players", "1", "0")],
        Aba::Nomes => &[("regen_names", "own", "original")],
        Aba::Cinzentos => &[("grey_players", "squad", "original")],
        Aba::Emprestimos => &[("loans", "on", "off"), ("budget_caps", "off", "original")],
        Aba::Publico => &[("attendance", "on", "off"), ("stadium", "on", "off")],
        Aba::Registro => &[("regen_origins", "1", "0")],
        _ => &[],
    }
}

/// As predefinições (docs/CONFIGURADOR.md §4): (nome pt, nome en, valores). As chaves de instalação (pasta, marca,
/// sobrescrever, log, vídeo, resolução, CD) ficam fora: dependem da instalação, não do gosto.
pub const PREDEFINICOES: &[(&str, &str, &[(&str, &str)])] = &[
    ("Original", "Original", &[("ages", "original"), ("ages_out_of_game", "original"), ("unattached", "original"), ("retire_idle_players", "0"), ("rule", "original"), ("grey_players", "original"), ("grey_signing", "0"), ("grey_players_names", "original"), ("manage_any_team", "0"), ("national_team_jobs", "0"), ("manager_offers", "0"), ("grey_players_template", "original"), ("loan_list", "any"), ("loan_level", "0"), ("regen_names", "original"), ("intake", "0"), ("loans", "off"), ("budget_caps", "original")]),
    ("Só o save", "Save only", &[("save_over_2gb", "1"), ("ages", "original"), ("ages_out_of_game", "original"), ("unattached", "original"), ("retire_idle_players", "0"), ("rule", "original"), ("grey_players", "original"), ("grey_signing", "0"), ("grey_players_names", "original"), ("manage_any_team", "0"), ("national_team_jobs", "0"), ("manager_offers", "0"), ("grey_players_template", "original"), ("loan_list", "any"), ("loan_level", "0"), ("regen_names", "original"), ("intake", "0"), ("loans", "off"), ("budget_caps", "original")]),
    ("Equilibrado", "Balanced", &[("ages", "custom"), ("younger_from_age", "22"), ("younger_by", "6"), ("ages_out_of_game", "original"), ("ca_cap_skip", "0.5"), ("contest_max_age", "18"), ("unattached", "original"),
        ("retire_idle_players", "1"), ("idle_days", "180"), ("idle_min_age", "28"), ("idle_rep", "1500"), ("idle_rep_per_year", "250"), ("protect_young_unemployed", "0"), ("rule", "new"),
        ("target_k", "50"), ("target_ca", "0"), ("sigma", "2500"), ("sigma_below", "1200"), ("level_floor", "0.002"), ("facilities_base", "0.4"), ("facilities_k", "0.06"), ("staff_min", "0.8"),
        ("staff_max", "1.2"), ("squad_limit", "48"), ("squad_exp", "0.5"), ("season_cap", "2"), ("surprise", "15"), ("temperature", "1"), ("intake", "1"), ("intake_per_club", "3"), ("intake_day", "season_end"), ("intake_clubs", "playable")]),
    ("Equilibrado, todos com clube", "Balanced, everyone with a club", &[("ages", "custom"), ("younger_from_age", "22"), ("younger_by", "6"), ("ages_out_of_game", "original"), ("ca_cap_skip", "0.5"), ("contest_max_age", "18"), ("unattached", "only_if_no_room"),
        ("retire_idle_players", "1"), ("idle_days", "180"), ("idle_min_age", "28"), ("idle_rep", "1500"), ("idle_rep_per_year", "250"), ("protect_young_unemployed", "0"), ("rule", "new"),
        ("target_k", "50"), ("target_ca", "0"), ("sigma", "2500"), ("sigma_below", "1200"), ("level_floor", "0.002"), ("facilities_base", "0.4"), ("facilities_k", "0.06"), ("staff_min", "0.8"),
        ("staff_max", "1.2"), ("squad_limit", "48"), ("squad_exp", "0.5"), ("season_cap", "2"), ("surprise", "15"), ("temperature", "1"), ("intake", "1"), ("intake_per_club", "3"), ("intake_day", "season_end"), ("intake_clubs", "playable")]),
];
