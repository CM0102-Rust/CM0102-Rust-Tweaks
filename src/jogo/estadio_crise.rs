//! `stadium_shrink = off`: a crise financeira não fecha mais arquibancadas (pedido do qww, 30/11 e 06/12/2026).
//!
//! Em `process_club_finance_events` (0x59ed70), quando o contador de aperto do clube (`finança+0x166`) passa de 50 e o
//! clube está numa liga ativa, o jogo tira o aquecimento (quem tem e reputação até 4.249) ou, com estádio acima de
//! 2.750 lugares, fecha parte de uma arquibancada (0x59f1fd..0x59f287: capacidade e sentados caem, o teto de expansão
//! sobe o mesmo tanto, notícia "stand closed"), zera o contador para 20 e pode baixar o treino (+0x7f). Nada disso mexe
//! no dinheiro. Repetido enquanto a dívida durar, deixa clube de primeira divisão com 2.500 lugares.
//!
//! Com `off`: o estádio e a notícia ficam como estão; o resto segue como no original (o contador volta a 20 e o treino
//! pode cair), então a crise continua tendo o mesmo ritmo e a mesma perda de instalações.

use super::*;

unsafe extern "C" fn registrar(capacidade: i32, clube: usize) {
    if crate::estudo::ligado() {
        let nome: String = core::slice::from_raw_parts((clube + 4) as *const u8, 51).iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
        registro::linha(&format!("stadium_shrink\tblocked\t{nome}\t{capacidade}"));
    }
}

#[unsafe(naked)]
unsafe extern "C" fn trecho() {
    // no lugar de 0x59f1fd (`cmp dword ptr [eax+0x3c], 0xabe; jle 0x59f2dc`); eax = estádio, esi = clube
    core::arch::naked_asm!(
        "mov ecx, dword ptr [eax + 0x3c]",
        "cmp ecx, 0xabe",
        "jg 2f",
        "push 0x59f2dc",
        "ret",
        "2:",
        "pushad",
        "push esi",
        "push ecx",
        "call {f}",
        "add esp, 8",
        "popad",
        "push 0x59f28a", // o contador volta a 20 e o treino pode cair, como depois do fechamento original
        "ret",
        f = sym registrar,
    );
}

pub(crate) unsafe fn instalar() {
    let caminho = std::env::current_exe().map(|p| p.with_file_name("tweaks.cfg")).unwrap_or_else(|_| "tweaks.cfg".into());
    let Ok(texto) = std::fs::read_to_string(caminho) else { return };
    let mut desligado = false;
    for (k, v) in texto.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
        if k.trim() == "stadium_shrink" {
            desligado = v.trim() == "off";
        }
    }
    if !desligado {
        return;
    }
    const ANTES: [u8; 13] = [0x81, 0x78, 0x3c, 0xbe, 0x0a, 0x00, 0x00, 0x0f, 0x8e, 0xd2, 0x00, 0x00, 0x00];
    if core::slice::from_raw_parts(0x59f1fd as *const u8, 13) != ANTES
        || core::slice::from_raw_parts(0x59f28a as *const u8, 7) != [0xc6, 0x87, 0x66, 0x01, 0x00, 0x00, 0x14]
    {
        return registro::linha("stadium_shrink: the stand closure at 0x59f1fd differs from 3.9.68; off");
    }
    crate::desviar(0x59f1fd, trecho as *const () as usize);
    registro::linha("stadium_shrink: off (a club in financial trouble no longer closes stands; the rest of the crisis is the original's)");
}
