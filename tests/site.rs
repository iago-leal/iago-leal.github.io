//! Confere os arquivos reais de `site/` com as regras do crate.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use portfolio_iago::{cartoes, semantica, variaveis};

fn arquivos(extensao: &str) -> Vec<PathBuf> {
    fn visitar(pasta: &Path, extensao: &str, saida: &mut Vec<PathBuf>) {
        for entrada in fs::read_dir(pasta).expect("pasta legível") {
            let caminho = entrada.expect("entrada legível").path();
            if caminho.is_dir() {
                visitar(&caminho, extensao, saida);
            } else if caminho.extension().is_some_and(|e| e == extensao) {
                saida.push(caminho);
            }
        }
    }
    let mut saida = Vec::new();
    visitar(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("site"),
        extensao,
        &mut saida,
    );
    saida.sort();
    saida
}

fn ler(caminho: &Path) -> String {
    fs::read_to_string(caminho).unwrap_or_else(|e| panic!("{}: {e}", caminho.display()))
}

#[test]
fn paginas_sao_semanticas() {
    let paginas = arquivos("html");
    assert!(!paginas.is_empty(), "nenhuma página em site/");
    let falhas: Vec<String> = paginas
        .iter()
        .flat_map(|p| {
            let nome = p.display().to_string();
            semantica::conferir(&ler(p))
                .into_iter()
                .map(move |f| format!("{nome}: {f}"))
        })
        .collect();
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

#[test]
fn cores_so_por_variaveis() {
    let falhas: Vec<String> = arquivos("css")
        .iter()
        .flat_map(|p| variaveis::conferir(&p.display().to_string(), &ler(p)))
        .collect();
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

#[test]
fn toda_variavel_usada_existe() {
    let folhas: Vec<String> = arquivos("css").iter().map(|p| ler(p)).collect();
    let definidas: BTreeSet<String> = folhas
        .iter()
        .flat_map(|c| variaveis::definidas(c))
        .collect();
    let faltando: Vec<String> = folhas
        .iter()
        .flat_map(|c| variaveis::usadas(c))
        .filter(|v| !definidas.contains(v))
        .collect();
    assert!(
        faltando.is_empty(),
        "variáveis usadas e não definidas: {faltando:?}"
    );
}

#[test]
fn cartoes_seguem_o_molde() {
    let falhas: Vec<String> = arquivos("html")
        .iter()
        .flat_map(|p| cartoes::conferir(&ler(p)))
        .collect();
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}

#[test]
fn numeros_do_topo_batem_com_os_cartoes() {
    let falhas: Vec<String> = arquivos("html")
        .iter()
        .flat_map(|p| cartoes::conferir_numeros(&ler(p)))
        .collect();
    assert!(falhas.is_empty(), "\n{}", falhas.join("\n"));
}
