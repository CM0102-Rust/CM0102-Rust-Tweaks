//! `free_development` (`original`, `balanced` ou `free`; padrão `original`): a redistribuição diária do CA do original
//! (relato do fórum de 02/12: jogadores parados a uns 15 do PA, caindo em boa forma). Medições em docs/EVOLUCAO.md.
//!
//! A evolução (`game_daily_staff_update` 0x5ce2d0) roda para cada jogador três vezes por ano (o dia dele, +120, +240).
//! Na primeira passagem da sessão o original copia e ordena o CA de todos os jogadores (vetor u16 em [0xae2d20],
//! 0x5d395c; a chave [0x9cd236] só é zerada, então o vetor fica o da carga do jogo; as fichas em [0xae2d24], [0xae236c]
//! delas). Todo dia em que algum CA mudou, ordena as fichas pelo CA novo e depois pelo PA (qsort com 0x5d6220) e devolve
//! a elas os valores do vetor na nova ordem, cortando no PA (0x5d587a..0x5d58de). A lista de valores de CA do mundo
//! fica congelada: um só sobe se outro descer. Como a evolução bruta sobe em média (uns +4 de CA por ano no mundo),
//! quem já está no PA não acompanha e perde lugar todo dia (a menos de 5 do PA, −13,6 a −19 de CA no ano seguinte).
//!
//! - `free`: sem a redistribuição (o `je` de 0x5d5880 vira `jmp`). O CA médio do mundo sobe uns 4 por ano e metade dos
//!   jogadores de 24 a 29 anos chega ao PA em três temporadas.
//! - `balanced`: no lugar da redistribuição, cada um fica com a própria evolução e o total do mundo continua o do
//!   vetor; a sobra sai de todos por igual, um ponto de cada vez de um jogador sorteado. Perto do PA, −1,2 por ano.
//!   Quem tem CA abaixo de 10 fica de fora: tirar ponto deles travou o jogo numa carreira (2001-278).
//!   ponytail: o laço tem teto (10 × jogadores, 4 tentativas por ponto); a sobra de um dia é de centenas de pontos.
use super::*;

unsafe extern "C" fn equilibrar() {
    let (n, fichas, valores) = (d(0xae236c), d(0xae2d24), d(0xae2d20));
    if n == 0 || fichas == 0 || valores == 0 || n > 2_000_000 {
        return;
    }
    let lista: Vec<usize> = (0..n).map(|i| d(fichas + 4 * i)).filter(|&f| f != 0).collect();
    // o que a evolução somou a mais no mundo hoje: o vetor do começo do dia tem a soma do original
    let soma_vetor: i64 = (0..n).map(|i| *((valores + 2 * i) as *const i16) as i64).sum();
    let soma_agora: i64 = lista.iter().map(|&f| w(f + 5) as i64).sum();
    let sobra = soma_agora - soma_vetor;
    // um ponto de cada vez, de um jogador sorteado (ou para ele, se faltou): a parte de cada um é igual, em média
    let (passo, mut falta) = (sobra.signum() as i32, sobra.abs().min(10 * lista.len() as i64));
    let mut tentativas = 4 * falta + 100;
    while falta > 0 && tentativas > 0 {
        tentativas -= 1;
        let f = lista[(sorteio(32768) as usize * lista.len()) / 32768];
        let ca = w(f + 5) as i32 - passo;
        if ca >= 10 && ca <= w(f + 7) as i32 {
            *((f + 5) as *mut i16) = ca as i16;
            falta -= 1;
        }
    }
}
#[unsafe(naked)]
unsafe extern "C" fn trecho() {
    // no lugar de 0x5d587a (`mov al, [esp+0x67]; test al, al; je 0x5d58e0`): com algum CA mudado hoje, o equilíbrio;
    // depois segue em 0x5d58e0, como o original depois da redistribuição dele
    core::arch::naked_asm!(
        "mov al, byte ptr [esp + 0x67]",
        "test al, al",
        "jz 2f",
        "pushad",
        "call {f}",
        "popad",
        "2:",
        "push 0x5d58e0",
        "ret",
        f = sym equilibrar,
    );
}

pub(crate) unsafe fn instalar() {
    let caminho = std::env::current_exe().map(|p| p.with_file_name("tweaks.cfg")).unwrap_or_else(|_| "tweaks.cfg".into());
    let Ok(texto) = std::fs::read_to_string(caminho) else { return };
    let mut modo = String::from("original");
    for (k, v) in texto.lines().filter_map(|l| l.split('#').next()?.split_once('=')) {
        if k.trim() == "free_development" {
            modo = v.trim().to_string();
        }
    }
    if modo != "free" && modo != "balanced" {
        return;
    }
    if core::slice::from_raw_parts(0x5d587a as *const u8, 8) != [0x8a, 0x44, 0x24, 0x67, 0x84, 0xc0, 0x74, 0x5e] {
        return registro::linha("free_development: the ability redistribution at 0x5d587a differs from 3.9.68; off");
    }
    if modo == "free" {
        crate::aplicar_trocas("free_development", &[(0x5d5880, &[0x74, 0x5e], &[0xeb, 0x5e])], true);
        registro::linha("free_development: free (each player keeps the ability his own development gives; no daily redistribution, the world's total ability grows)");
    } else {
        crate::desviar(0x5d587a, trecho as *const () as usize);
        registro::linha("free_development: balanced (each player keeps his own development; the world's total ability stays the original's, taken from everyone equally)");
    }
}
