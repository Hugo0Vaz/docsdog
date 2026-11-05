//! Benchmark de `docsdog check` em 2000 artefatos (T-29: mediana <= 500ms em
//! build release).

use std::fs;
use std::path::Path;

use criterion::{Criterion, criterion_group, criterion_main};
use docsdog_core::carregar::carregar_diretorio;
use docsdog_core::validar::{ConfiguracaoValidacao, validar};

const TOTAL_UH: usize = 20;
const TOTAL_UC: usize = 20;
const TOTAL_REQ: usize = 980;
const TOTAL_AC: usize = 980;

fn gerar_fixture(raiz: &Path) {
    for i in 1..=TOTAL_UH {
        let id = format!("UH-{i:04}");
        let dir = raiz.join("uh");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{id}.md")),
            format!(
                "---\nid: {id}\ntitulo: Historia {i}\nstatus: aprovado\nversao: 1\nresponsavel: Bench\n---\n\n# {id}\n\n**Como** usuario\n**Quero** X\n**Para** Y\n\n## Contexto\nGerado para benchmark.\n"
            ),
        )
        .unwrap();
    }

    for i in 1..=TOTAL_UC {
        let id = format!("UC-{i:04}");
        let uh = format!("UH-{:04}", (i % TOTAL_UH) + 1);
        let dir = raiz.join("uc");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{id}.md")),
            format!(
                "---\nid: {id}\ntitulo: Caso de uso {i}\nstatus: aprovado\nversao: 1\nresponsavel: Bench\natores:\n  primario: Usuario\nhistorias: [{uh}]\n---\n\n# {id}\n\n## Pre-condicoes\nX.\n\n## Gatilho\nY.\n\n## Fluxo principal\n1. Passo.\n\n## Pos-condicoes\nZ.\n"
            ),
        )
        .unwrap();
    }

    for i in 1..=TOTAL_REQ {
        let id = format!("REQ-{i:04}");
        let uc = format!("UC-{:04}", (i % TOTAL_UC) + 1);
        let dir = raiz.join("reqs");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{id}.md")),
            format!(
                "---\nid: {id}\ntitulo: Requisito {i}\nstatus: aprovado\nversao: 1\nresponsavel: Bench\ntipo: funcional\norigem: [{uc}]\n---\n\n# {id}\n\n## Enunciado\nO sistema deve fazer {i}.\n\n## Justificativa\nPorque sim.\n"
            ),
        )
        .unwrap();
    }

    for i in 1..=TOTAL_AC {
        let id = format!("AC-{i:04}");
        let req = format!("REQ-{:04}", (i % TOTAL_REQ) + 1);
        let dir = raiz.join("ac");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join(format!("{id}.md")),
            format!(
                "---\nid: {id}\ntitulo: Criterio {i}\nstatus: aprovado\nversao: 1\nresponsavel: Bench\nverifica: [{req}]\n---\n\n# {id}\n\n## Cenario\n```gherkin\nDado X\nQuando Y\nEntao Z\n```\n"
            ),
        )
        .unwrap();
    }
}

fn bench_check(c: &mut Criterion) {
    let dir = tempfile::tempdir().unwrap();
    gerar_fixture(dir.path());
    let config = ConfiguracaoValidacao::default();

    c.bench_function("check_2000_artefatos", |b| {
        b.iter(|| {
            let resultados = carregar_diretorio(dir.path());
            let docs: Vec<_> = resultados.into_iter().filter_map(Result::ok).collect();
            validar(&docs, &config)
        });
    });
}

criterion_group!(benches, bench_check);
criterion_main!(benches);
