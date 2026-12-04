//! `professional_status`: o clube que entra numa divisão forte vira profissional (pedido do joekeeno85, 25/11/2026).
//!
//! O byte +0x64 do clube é a situação: 1 profissional, 2 semiprofissional, 3 amador. O original só a muda por regras
//! fixas de alguns países no fim da temporada (0x68a980) e, quando um clube entra numa divisão carregada
//! (0x6830b0, `league.cpp`), sobe o amador para semiprofissional. Espanha, Portugal e outros nunca mudam
//! (docs/PROFISSIONALIZACAO.md).
//!
//! Modo `league`: no mesmo ponto da entrada na divisão (0x683177, o fim de 0x6830b0), além da regra do original, o clube
//! fica profissional se a reputação da divisão (+0x69 da competição, 1 a 20) for pelo menos
//! `professional_league_reputation`, e pelo menos semiprofissional se for pelo menos
//! `semi_professional_league_reputation`. Só sobe; as descidas do original continuam.

use super::*;

static mut REP_PRO: i16 = 9;
static mut REP_SEMI: i16 = 5;

unsafe fn nome(p: usize) -> String {
    core::slice::from_raw_parts((p + 4) as *const u8, 51).iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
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
    if *status != if antes == 3 { 2 } else { antes } && crate::estudo::ligado() {
        registro::linha(&format!("professional_status\t{}\t{} -> {}\t{}\trep {}", nome(clube), antes, *status, nome(divisao), rep));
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

pub(crate) unsafe fn instalar() {
    let caminho = std::env::current_exe().map(|p| p.with_file_name("tweaks.cfg")).unwrap_or_else(|_| "tweaks.cfg".into());
    let Ok(texto) = std::fs::read_to_string(caminho) else { return };
    let mut modo = String::from("original");
    for (k, v) in texto.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
        match k.trim() {
            "professional_status" => modo = v.trim().to_string(),
            "professional_league_reputation" => REP_PRO = v.trim().parse().unwrap_or(9),
            "semi_professional_league_reputation" => REP_SEMI = v.trim().parse().unwrap_or(5),
            _ => {}
        }
    }
    if modo != "league" {
        return;
    }
    const ANTES: [u8; 21] = [0x8b, 0x4d, 0x00, 0x8b, 0x04, 0x8f, 0x5f, 0x85, 0xc0, 0x74, 0x0a, 0x80, 0x7e, 0x64, 0x03, 0x75, 0x04, 0xc6, 0x46, 0x64, 0x02];
    if core::slice::from_raw_parts(0x683177 as *const u8, 21) != ANTES {
        return registro::linha("professional_status: the end of 0x6830b0 differs from 3.9.68; off");
    }
    crate::desviar(0x683177, trecho as *const () as usize);
    let (pro, semi) = (REP_PRO, REP_SEMI);
    registro::linha(&format!(
        "professional_status: league (a club joining a division of reputation {pro} or more turns professional, {semi} or more at least semi-professional)"
    ));
}
