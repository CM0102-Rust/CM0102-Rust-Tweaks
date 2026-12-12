//! `professional_status`: a situação profissional dos clubes pelo gosto do jogador (pedido do joekeeno85, 25/11/2026;
//! peças 1 e 2 da personalização, 11/12/2026).
//!
//! O byte +0x64 do clube é a situação: 1 profissional, 2 semiprofissional, 3 amador. O original só a muda por regras
//! fixas de alguns países no fim da temporada (0x68a980) e, quando um clube entra numa divisão carregada
//! (0x6830b0, `league.cpp`), sobe o amador para semiprofissional. Espanha, Portugal e outros nunca mudam
//! (docs/PROFISSIONALIZACAO.md). Quatro regras, cada uma desligada por padrão:
//!
//! - `professional_status = league`: no ponto da entrada na divisão (0x683177, o fim de 0x6830b0), além da regra do
//!   original, o clube fica profissional se a reputação da divisão (+0x69 da competição, 1 a 20) for pelo menos
//!   `professional_league_reputation`, e pelo menos semiprofissional se for pelo menos
//!   `semi_professional_league_reputation`. Só sobe.
//! - `professional_club_reputation` / `semi_professional_club_reputation` (0 = desligada): na virada da temporada de cada
//!   nação, o clube cuja reputação (+0x80) chega ao valor sobe, mesmo sem mudar de divisão. Só sobe.
//! - `professional_status_down = keep`: as descidas fixas do original (0x68a980 com o último argumento 0) não valem mais.
//! - `professional_status_down = league`: também sem as descidas do original; na virada da temporada, o profissional
//!   que veio de uma divisão forte (a anterior pelo histórico de ligas, com reputação de pelo menos
//!   `professional_league_reputation`) e está numa fraca vira semiprofissional depois de `professional_status_grace`
//!   temporadas completas nela (0 = na primeira virada). As temporadas vêm do histórico de ligas do próprio clube
//!   (`Club_History::get_league_history` 0x443380): nada novo vai para o save.
//!
//! A virada da temporada é o fim do laço de `game_season_update_pass` (0x5d5dd4): as competições da entrada (uma das 35,
//! em 0xb63d60, uma por nação) acabaram de começar a temporada nova, com subidas e descidas feitas. A descida vem antes
//! da regra da reputação do clube: um clube famoso numa divisão fraca continua profissional.

use super::*;

static mut REP_PRO: i16 = 9;
static mut REP_SEMI: i16 = 5;
static mut CLUBE_PRO: i16 = 0;
static mut CLUBE_SEMI: i16 = 0;
static mut DESCIDA_LIGA: bool = false;
static mut CARENCIA: i32 = 0;

unsafe fn nome(p: usize) -> String {
    core::slice::from_raw_parts((p + 4) as *const u8, 51).iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

unsafe fn anotar(clube: usize, antes: u8, motivo: &str, valor: i32) {
    if crate::estudo::ligado() {
        let div = d(clube + 0x57);
        let divisao = if div != 0 { nome(div) } else { String::new() };
        registro::linha(&format!("professional_status\t{}\t{} -> {}\t{}\t{} {}", nome(clube), antes, *((clube + 0x64) as *const u8), divisao, motivo, valor));
    }
}

unsafe extern "C" fn regra(clube: usize, divisao: usize) {
    let status = (clube + 0x64) as *mut u8;
    let antes = *status;
    if antes == 3 {
        *status = 2; // a regra do original
    }
    let rep = w(divisao + 0x69);
    if rep >= REP_PRO {
        *status = 1;
    } else if rep >= REP_SEMI && *status > 2 {
        *status = 2;
    }
    // no log de estudo, só o que a regra nova muda além da do original
    if *status != if antes == 3 { 2 } else { antes } {
        anotar(clube, antes, "rep", rep as i32);
    }
}

#[unsafe(naked)]
unsafe extern "C" fn trecho() {
    // no lugar de 0x683177..0x68318c; esi = clube, ebp = divisão nova, edi = [0xadadfc] (a tabela das divisões carregadas)
    core::arch::naked_asm!(
        "mov ecx, dword ptr [ebp]",
        "mov eax, dword ptr [edi + ecx*4]",
        "pop edi",
        "test eax, eax",
        "jz 2f",
        "pushad",
        "push ebp", // o registro da divisão (o mesmo que vai para +0x57 do clube), não o objeto da liga em eax
        "push esi",
        "call {f}",
        "add esp, 8",
        "popad",
        "2:",
        "pop esi",
        "pop ebp",
        "ret 0xc",
        f = sym regra,
    );
}

/// O objeto da competição carregada do registro `rec` (ou 0).
unsafe fn carregada(rec: usize) -> usize {
    let tabela = d(0xadadfc);
    if rec == 0 || tabela == 0 { 0 } else { d(tabela + d(rec) * 4) }
}

/// Pelo histórico de ligas do clube (0x443380): quantas temporadas seguidas antes de `ano` ele jogou na
/// competição `id`, e em que competição jogou na temporada anterior a essa sequência (0 = sem registro).
/// O +0x5b do clube não serve: o jogo o regrava com a divisão atual a cada temporada.
unsafe fn historico_na_divisao(clube: usize, id: usize, ano: i16) -> (i32, usize) {
    let historia = d(0xad9da8);
    if historia == 0 {
        return (0, 0);
    }
    let lista_de: unsafe extern "thiscall" fn(usize, usize) -> usize = core::mem::transmute(0x443380usize);
    let lista = lista_de(historia, clube);
    if lista == 0 {
        return (0, 0);
    }
    // LLIST: cabeça em +2; o nó tem os dados em +0 e o próximo em +6; cada registro: id da competição (+0), ano (+4)
    let mut anos = Vec::new();
    let mut no = d(lista + 2);
    while no != 0 {
        let reg = d(no);
        if reg != 0 {
            anos.push((d(reg), w(reg + 4)));
        }
        no = d(no + 6);
    }
    let destruir: unsafe extern "thiscall" fn(usize) = core::mem::transmute(0x68d040usize);
    let liberar: unsafe extern "C" fn(usize) = core::mem::transmute(0x944c94usize);
    destruir(lista);
    liberar(lista);
    let mut k = 0;
    while anos.contains(&(id, ano - 1 - k as i16)) {
        k += 1;
    }
    let antes = anos.iter().find(|r| r.1 == ano - 1 - k as i16).map_or(0, |r| r.0 + 1);
    // ponytail: a entrada da temporada que começa (ano) já pode estar na lista (Portugal, Escócia); a contagem começa em ano-1
    (k, antes)
}

/// A virada da temporada de uma entrada (0xb63d60 + k*0x48; +0 a nação): os clubes da nação nas divisões carregadas.
unsafe extern "C" fn virada(entrada: usize) {
    let nacao = d(entrada);
    let (clubes, n) = (d(0xae23b4), d(0xae235c));
    if nacao == 0 || clubes == 0 {
        return;
    }
    for i in 0..n {
        let c = clubes + 0x245 * i;
        let div = d(c + 0x57);
        if d(c + 0x53) != nacao || carregada(div) == 0 {
            continue;
        }
        let status = (c + 0x64) as *mut u8;
        if DESCIDA_LIGA && *status == 1 && w(div + 0x69) < REP_PRO {
            let (k, antes) = historico_na_divisao(c, d(div), w(carregada(div) + 0x40));
            // a divisão anterior à sequência na atual (registro de competição: [0xae23d0] + id*0x6b)
            if antes != 0 && k >= CARENCIA && w(d(0xae23d0) + (antes - 1) * 0x6b + 0x69) >= REP_PRO {
                *status = 2;
                anotar(c, 1, "seasons", k);
            }
        }
        let rep = w(c + 0x80);
        let antes = *status;
        if CLUBE_PRO > 0 && rep >= CLUBE_PRO {
            *status = 1;
        } else if CLUBE_SEMI > 0 && rep >= CLUBE_SEMI && *status > 2 {
            *status = 2;
        }
        if *status != antes {
            anotar(c, antes, "club rep", rep as i32);
        }
    }
}

#[unsafe(naked)]
unsafe extern "C" fn trecho_virada() {
    // no lugar de 0x5d5dd4..0x5d5dda (`inc ebp; cmp edi, 0xa; jl 0x5d5df6`); esi = a entrada da temporada
    core::arch::naked_asm!(
        "pushad",
        "push esi",
        "call {f}",
        "add esp, 4",
        "popad",
        "inc ebp",
        "cmp edi, 0xa",
        "jl 2f",
        "push 0x5d5dda",
        "ret",
        "2:",
        "push 0x5d5df6",
        "ret",
        f = sym virada,
    );
}

pub(crate) unsafe fn instalar() {
    let caminho = std::env::current_exe().map(|p| p.with_file_name("tweaks.cfg")).unwrap_or_else(|_| "tweaks.cfg".into());
    let Ok(texto) = std::fs::read_to_string(caminho) else { return };
    let mut modo = String::from("original");
    let mut descida = String::from("original");
    for (k, v) in texto.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
        let v = v.trim();
        match k.trim() {
            "professional_status" => modo = v.to_string(),
            "professional_league_reputation" => REP_PRO = v.parse().unwrap_or(9),
            "semi_professional_league_reputation" => REP_SEMI = v.parse().unwrap_or(5),
            "professional_club_reputation" => CLUBE_PRO = v.parse::<i16>().unwrap_or(0).max(0),
            "semi_professional_club_reputation" => CLUBE_SEMI = v.parse::<i16>().unwrap_or(0).max(0),
            "professional_status_down" => descida = v.to_string(),
            "professional_status_grace" => CARENCIA = v.parse::<i32>().unwrap_or(0).clamp(0, 50),
            _ => {}
        }
    }
    let (pro, semi) = (REP_PRO, REP_SEMI);
    if modo == "league" {
        const ANTES: [u8; 21] = [0x8b, 0x4d, 0x00, 0x8b, 0x04, 0x8f, 0x5f, 0x85, 0xc0, 0x74, 0x0a, 0x80, 0x7e, 0x64, 0x03, 0x75, 0x04, 0xc6, 0x46, 0x64, 0x02];
        if core::slice::from_raw_parts(0x683177 as *const u8, 21) != ANTES {
            registro::linha("professional_status: the end of 0x6830b0 differs from 3.9.68; off");
        } else {
            crate::desviar(0x683177, trecho as *const () as usize);
            registro::linha(&format!(
                "professional_status: league (a club joining a division of reputation {pro} or more turns professional, {semi} or more at least semi-professional)"
            ));
        }
    }
    if descida == "keep" || descida == "league" {
        // 0x68a980 com o último argumento 0 rebaixa a situação: os dois `jge` que pulam a escrita viram `jmp`
        if crate::aplicar_trocas("professional_status_down", &[(0x68a9d6, &[0x7d, 0x03], &[0xeb, 0x03]), (0x68aa13, &[0x7d, 0x03], &[0xeb, 0x03])], true) {
            DESCIDA_LIGA = descida == "league";
        } else {
            descida = String::from("original");
        }
    }
    if CLUBE_PRO > 0 || CLUBE_SEMI > 0 || DESCIDA_LIGA {
        if core::slice::from_raw_parts(0x5d5dd4 as *const u8, 6) != [0x45, 0x83, 0xff, 0x0a, 0x7c, 0x1c] {
            DESCIDA_LIGA = false;
            return registro::linha("professional_status: the season turnover at 0x5d5dd4 differs from 3.9.68; club reputation and league demotions off");
        }
        crate::desviar(0x5d5dd4, trecho_virada as *const () as usize);
        let (cp, cs, g) = (CLUBE_PRO, CLUBE_SEMI, CARENCIA);
        registro::linha(&format!(
            "professional_status: at each season turnover, club reputation {cp} or more turns professional, {cs} or more at least semi-professional (0 = off); demotions: {descida}{}",
            if DESCIDA_LIGA { format!(" (a professional club that came from a division of reputation {pro} or more drops to semi-professional after {g} full seasons in a weaker one)") } else { String::new() }
        ));
    } else if descida == "keep" {
        registro::linha("professional_status: demotions: keep (the original's season-end demotions are off)");
    }
}
