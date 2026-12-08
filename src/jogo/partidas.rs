//! Estudo das partidas (só com `TWEAKS_ESTUDO=1`, pedido do qww de 06/12/2026: menos chutes e gols a cada temporada).
//!
//! Na entrada de `match_day_apply_match_result` (0x6b5f00, cdecl, o argumento é a entrada do dia de jogo): a entrada
//! traz em +4 a cópia da partida (+4 o id da competição, +0x20 o mandante, +0x24 o visitante, +0x47 e +0x48 os gols;
//! -3 = sem resultado) e em +0x5f o registro de estatísticas de 0xd7a bytes (`Match_Stats::record_match` 0x7293f0),
//! com um bloco de 0x625 bytes por lado em +0x11f: +8 os chutes, +9 os chutes no gol (lidos por
//! `refresh_match_stats_values` 0x71e750). Cada partida vira uma linha de `estudo_partidas.tsv`.

use super::*;

static mut LINHAS: Vec<String> = Vec::new();
static mut DIA: String = String::new();

unsafe fn nome(p: usize) -> String {
    core::slice::from_raw_parts(p as *const u8, 51).iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

unsafe fn gravar() {
    let linhas = &mut *core::ptr::addr_of_mut!(LINHAS);
    if linhas.is_empty() {
        return;
    }
    let caminho = std::env::current_exe().map(|p| p.with_file_name("estudo_partidas.tsv")).unwrap_or_else(|_| "estudo_partidas.tsv".into());
    let novo = !caminho.exists();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(caminho) {
        use std::io::Write;
        let mut t = String::new();
        if novo {
            t.push_str("date\tcomp\tleague_match\tdivision\tdiv_rep\thome\taway\thome_goals\taway_goals\thome_shots\taway_shots\thome_on_target\taway_on_target\n");
        }
        for l in linhas.iter() {
            t.push_str(l);
            t.push('\n');
        }
        let _ = f.write_all(t.as_bytes());
    }
    linhas.clear();
}

static mut ULTIMA_FOTO: i32 = -1000;

/// A tabela do desempenho das táticas ([0xde1d08] + 0: 0x28 bytes por tática; `Tactics::record_tactic_result` 0x896290
/// soma, a cada partida da IA pelo motor, +2 jogos, +4/+6/+8 V/E/D, +0xa/+0xc gols pró/contra, +0xe pontos e refaz as
/// notas f64 +0x10/+0x18/+0x20; a escolha da tática da IA, 0x6e0230, pesa a nota por min(jogos, 3000)): uma foto a cada
/// 30 dias em `estudo_taticas.tsv`.
unsafe fn foto_das_taticas(dia: &str) {
    let hoje = w(0xae2c92) as i32 * 366 + w(0xae2c90) as i32;
    if hoje - ULTIMA_FOTO < 30 {
        return;
    }
    ULTIMA_FOTO = hoje;
    let tat = d(0xde1d08);
    if tat == 0 || d(tat) == 0 {
        return;
    }
    let n = (d(tat + 0x5fd) as i32).wrapping_add(d(tat + 0x5f5) as i32);
    if !(1..=500).contains(&n) {
        return;
    }
    let caminho = std::env::current_exe().map(|p| p.with_file_name("estudo_taticas.tsv")).unwrap_or_else(|_| "estudo_taticas.tsv".into());
    let novo = !caminho.exists();
    let mut t = String::new();
    if novo {
        t.push_str("date\tindex\ttactic\tgames\twins\tdraws\tlosses\tgoals_for\tgoals_against\tpoints\tall_out_attack_score\tattack_score\tdefensive_score\n");
    }
    for k in 0..n as usize {
        let f = d(tat) + 0x28 * k;
        let i = |o: usize| w(f + o) as i16;
        let x = |o: usize| core::ptr::read_unaligned((f + o) as *const f64);
        t.push_str(&format!(
            "{dia}\t{k}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.4}\t{:.4}\t{:.4}\n",
            w(f) as u16, i(2), i(4), i(6), i(8), i(0xa), i(0xc), i(0xe), x(0x10), x(0x18), x(0x20)
        ));
    }
    if let Ok(mut arq) = std::fs::OpenOptions::new().create(true).append(true).open(caminho) {
        use std::io::Write;
        let _ = arq.write_all(t.as_bytes());
    }
}

unsafe extern "C" fn registrar(entrada: usize) {
    if entrada == 0 {
        return;
    }
    let dia = crate::data_do_jogo();
    if *core::ptr::addr_of!(DIA) != dia {
        gravar();
        foto_das_taticas(&dia);
        *core::ptr::addr_of_mut!(DIA) = dia.clone();
    }
    let (gm, gv) = (b(entrada + 0x47) as i8, b(entrada + 0x48) as i8);
    let (mandante, visitante, reg) = (d(entrada + 0x20), d(entrada + 0x24), d(entrada + 0x5f));
    if gm < 0 || gv < 0 || mandante == 0 || visitante == 0 || reg == 0 {
        return;
    }
    let comp = d(entrada + 4) as i32;
    let divisao = d(mandante + 0x57);
    let (div_nome, div_rep, da_liga) =
        if divisao != 0 { (nome(divisao + 4), w(divisao + 0x69) as i16, d(divisao) as i32 == comp) } else { (String::new(), 0, false) };
    let linha = format!(
        "{dia}\t{comp}\t{}\t{div_nome}\t{div_rep}\t{}\t{}\t{gm}\t{gv}\t{}\t{}\t{}\t{}",
        da_liga as u8,
        nome(mandante + 4),
        nome(visitante + 4),
        b(reg + 0x127),
        b(reg + 0x74c),
        b(reg + 0x128),
        b(reg + 0x74d)
    );
    (*core::ptr::addr_of_mut!(LINHAS)).push(linha);
}

#[unsafe(naked)]
unsafe extern "C" fn trecho() {
    // no lugar de 0x6b5f00 (`sub esp, 0x258`); [esp + 4] = a entrada
    core::arch::naked_asm!(
        "pushad",
        "push dword ptr [esp + 0x24]",
        "call {f}",
        "add esp, 4",
        "popad",
        "sub esp, 0x258",
        "push 0x6b5f06",
        "ret",
        f = sym registrar,
    );
}

/// `TWEAKS_TATICAS_FIXAS=1` (experimento do estudo): `Tactics::record_tactic_result` (0x896290, thiscall, ret 4) não
/// soma nada, e a tabela do desempenho das táticas fica a da carga do jogo.
#[unsafe(naked)]
unsafe extern "C" fn sem_aprendizado() {
    core::arch::naked_asm!("mov eax, 1", "ret 4");
}

pub(crate) unsafe fn instalar() {
    if std::env::var("TWEAKS_TATICAS_FIXAS").map(|v| v == "1").unwrap_or(false) {
        if core::slice::from_raw_parts(0x896290 as *const u8, 6) == [0x55, 0x8b, 0xec, 0x83, 0xe4, 0xf8] {
            crate::desviar(0x896290, sem_aprendizado as *const () as usize);
            registro::linha("match study: the tactic results table is frozen (TWEAKS_TATICAS_FIXAS=1)");
        }
    }
    if core::slice::from_raw_parts(0x6b5f00 as *const u8, 6) != [0x81, 0xec, 0x58, 0x02, 0x00, 0x00] {
        return registro::linha("match study: 0x6b5f00 differs from 3.9.68; off");
    }
    crate::desviar(0x6b5f00, trecho as *const () as usize);
}
