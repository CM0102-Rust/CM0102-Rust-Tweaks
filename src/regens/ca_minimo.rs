//! `regen_ca_min` (0 = o original): o CA mínimo de um regen ao nascer. Pedido do fórum (29/11): com o "regen CA level
//! reset" do NickPatcher, a idade dos regens fica com o patch dele (o Tweaks não mexe numa rotina alterada); sem ele, os
//! regens jovens nascem fracos. A chamada da fila (0x7a664f, `process_regen_queue`, a única de
//! `regenerate_as_youth_player` 0x7abac0, thiscall(fila, pessoa)) passa por aqui, por cima do que já estiver nela (o
//! `regen_origins`, a fornada): depois da criação, se o CA da ficha (+0x61, +5) ficou abaixo do mínimo, sobe até ele, o
//! PA (+7) fica pelo menos igual, e as reputações (+9 atual, +0xb em casa, +0xd mundial) saem do CA novo como a 0x7abac0
//! faz (0x7d + sorteio(0x2ee) + CA × 15; em casa, + sorteio(0x32); mundial 1). Vale para os regens da fornada também.

use super::*;

static mut MINIMO: i32 = 0;
static mut T_CRIAR: usize = 0;

unsafe extern "thiscall" fn criar(fila: usize, p: usize) {
    let f: unsafe extern "thiscall" fn(usize, usize) = core::mem::transmute(T_CRIAR);
    f(fila, p);
    let ficha = if p != 0 { d(p + 0x61) } else { 0 };
    if ficha == 0 {
        return;
    }
    let ca = w(ficha + 5) as i32;
    if ca >= MINIMO {
        return;
    }
    let pa_antes = w(ficha + 7) as i32;
    let pa = pa_antes.max(MINIMO);
    core::ptr::write_unaligned((ficha + 5) as *mut i16, MINIMO as i16);
    core::ptr::write_unaligned((ficha + 7) as *mut i16, pa as i16);
    let atual = 0x7d + sorteio(0x2ee) + MINIMO * 15;
    core::ptr::write_unaligned((ficha + 9) as *mut i16, atual.min(10000) as i16);
    core::ptr::write_unaligned((ficha + 0xb) as *mut i16, (atual + sorteio(0x32)).min(10000) as i16);
    if crate::estudo::ligado() {
        registro::linha(&format!("regen_ca_min\t{}\tperson {}\tage {}\tCA {} -> {}\tPA {} -> {}", crate::data_do_jogo(), d(p), crate::b(p + 0x18), ca, { MINIMO },
            pa_antes, pa));
    }
}

pub(crate) unsafe fn instalar() {
    let caminho = std::env::current_exe().map(|p| p.with_file_name("tweaks.cfg")).unwrap_or_else(|_| "tweaks.cfg".into());
    let Ok(texto) = std::fs::read_to_string(caminho) else { return };
    for linha in texto.lines() {
        let linha = linha.split('#').next().unwrap_or("");
        if let Some((k, v)) = linha.split_once('=') {
            if k.trim() == "regen_ca_min" {
                MINIMO = v.trim().parse::<i32>().unwrap_or(0).clamp(0, 200);
            }
        }
    }
    if MINIMO <= 0 {
        return;
    }
    let em = 0x7a664fusize;
    if *(em as *const u8) != 0xe8 {
        return registro::linha("regen CA minimum: the regen queue's call at 0x7a664f isn't a call; off");
    }
    T_CRIAR = (core::ptr::read_unaligned((em + 1) as *const i32) as usize).wrapping_add(em + 5);
    crate::fornada::trocar_call(em, criar as *const () as usize);
    registro::linha(&format!("regen CA minimum: a regen is born with CA {} or more (the game's own CA when higher)", { MINIMO }));
}
