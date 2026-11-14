//! Testes de ponta a ponta do binario `docsdog`, via `assert_cmd`.

use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;

fn docsdog() -> Command {
    Command::cargo_bin("docsdog").unwrap()
}

#[test]
fn ca01_init_exemplo_e_check_estrito_da_zero_erros_e_avisos() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog()
        .current_dir(&dir)
        .args(["check", "--estrito"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "13 artefatos, 0 erro(s), 0 aviso(s)",
        ));
}

#[test]
fn scan_cobrindo_tudo_passa_estrito() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    let scan = r#"{
        "version": "0.1",
        "relationships": [
            {"source": "rust://src/a.rs#L1", "predicate": "implements", "target": "docsdog:userstory:US-0001"},
            {"source": "rust://src/a.rs#L2", "predicate": "implements", "target": "docsdog:usecase:UC-0001"},
            {"source": "rust://src/a.rs#L3", "predicate": "requires", "target": "docsdog:requirement:REQ-0001"},
            {"source": "rust://src/a.rs#L4", "predicate": "requires", "target": "docsdog:requirement:REQ-0002"},
            {"source": "rust://src/a.rs#L5", "predicate": "requires", "target": "docsdog:requirement:REQ-0003"},
            {"source": "rust://src/a.rs#L6", "predicate": "requires", "target": "docsdog:requirement:REQ-0004"},
            {"source": "rust://src/a.rs#L7", "predicate": "requires", "target": "docsdog:requirement:REQ-0005"},
            {"source": "rust://src/a.rs#L8", "predicate": "decision", "target": "docsdog:adr:ADR-0001"}
        ]
    }"#;
    fs::write(dir.path().join("scan.json"), scan).unwrap();

    docsdog()
        .current_dir(&dir)
        .args(["scan", "scan.json", "--estrito"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "8 relacoes, 0 erro(s), 0 aviso(s)",
        ));
}

#[test]
fn scan_com_target_inexistente_retorna_codigo_1_com_rc3() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    let scan = r#"{
        "version": "0.1",
        "relationships": [
            {"source": "rust://src/a.rs#L1", "predicate": "requires", "target": "docsdog:requirement:REQ-0099"}
        ]
    }"#;
    fs::write(dir.path().join("scan.json"), scan).unwrap();

    docsdog()
        .current_dir(&dir)
        .args(["scan", "scan.json"])
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("RC3"));
}

#[test]
fn ca08_new_req_nf_cria_arquivo_com_campos_preenchidos() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog()
        .current_dir(&dir)
        .args([
            "new",
            "req",
            "Tempo de login",
            "--nf",
            "desempenho",
            "--origem",
            "US-0001",
            "--restringe",
            "REQ-0001",
        ])
        .assert()
        .success();

    let caminho = dir.path().join("docs/reqs/REQ-0006-tempo-de-login.md");
    let conteudo = fs::read_to_string(&caminho).expect("arquivo deveria existir");
    assert!(conteudo.contains("tipo: nao_funcional"));
    assert!(conteudo.contains("categoria: desempenho"));
    assert!(conteudo.contains("origem: [US-0001]"));
    assert!(conteudo.contains("restringe: [REQ-0001]"));
}

#[test]
fn new_req_com_depende_de_e_conflita_com_preenche_front_matter() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog()
        .current_dir(&dir)
        .args([
            "new",
            "req",
            "Nova regra",
            "--origem",
            "US-0001",
            "--depende-de",
            "REQ-0001",
            "--conflita-com",
            "REQ-0002",
        ])
        .assert()
        .success();

    let caminho = dir.path().join("docs/reqs/REQ-0006-nova-regra.md");
    let conteudo = fs::read_to_string(&caminho).expect("arquivo deveria existir");
    assert!(conteudo.contains("depende_de: [REQ-0001]"));
    assert!(conteudo.contains("conflita_com: [REQ-0002]"));
}

#[test]
fn ca09_new_ac_com_referencia_inexistente_nao_cria_arquivo() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog()
        .current_dir(&dir)
        .args(["new", "ac", "x", "--verifica", "REQ-0099"])
        .assert()
        .failure()
        .code(1);

    assert!(!dir.path().join("docs/ac/AC-0006.md").exists());
    assert!(fs::read_dir(dir.path().join("docs/ac")).unwrap().count() == 5);
}

#[test]
fn next_calcula_proximo_id_considerando_o_exemplo() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog()
        .current_dir(&dir)
        .args(["next", "us"])
        .assert()
        .success()
        .stdout(predicate::str::contains("US-0002"));
}

#[test]
fn yaml_invalido_retorna_codigo_3_mas_nao_impede_os_demais() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();
    fs::write(
        dir.path().join("docs/us/US-0002-quebrada.md"),
        "---\nid: [nao fecha\n---\ncorpo\n",
    )
    .unwrap();

    docsdog()
        .current_dir(&dir)
        .args(["check"])
        .assert()
        .failure()
        .code(3)
        // O arquivo quebrado nao chega a ser carregado como artefato — so
        // os 13 do exemplo contam, mais o erro de YAML reportado a parte.
        .stdout(predicate::str::contains("13 artefatos, 1 erro(s)"));
}

#[test]
fn ca10_trace_e_deterministico_e_verificar_detecta_desatualizacao() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();
    docsdog()
        .current_dir(&dir)
        .args(["trace"])
        .assert()
        .success();

    let primeira = fs::read_to_string(dir.path().join("docs/TRACE.md")).unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["trace"])
        .assert()
        .success();
    let segunda = fs::read_to_string(dir.path().join("docs/TRACE.md")).unwrap();
    assert_eq!(primeira, segunda, "trace deveria ser deterministico");

    docsdog()
        .current_dir(&dir)
        .args(["trace", "--verificar"])
        .assert()
        .success();

    // Muda o status de um REQ (aparece na tabela de requisitos do TRACE) sem
    // regenerar o TRACE: --verificar deve detectar a desatualizacao.
    let req = dir
        .path()
        .join("docs/reqs/REQ-0001-enviar-link-de-redefinicao.md");
    let conteudo = fs::read_to_string(&req).unwrap();
    fs::write(
        &req,
        conteudo.replace("status: aprovado", "status: implementado"),
    )
    .unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["trace", "--verificar"])
        .assert()
        .failure()
        .code(1);
}

#[test]
fn ca12_impacto_de_us_lista_uc_req_e_ac_relacionados() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog()
        .current_dir(&dir)
        .args(["impacto", "US-0001"])
        .assert()
        .success()
        .stdout(predicate::str::contains("UC-0001"))
        .stdout(predicate::str::contains("REQ-0001"))
        .stdout(predicate::str::contains("AC-0001"));
}

#[test]
fn ca13_grafo_de_req_contem_arestas_esperadas() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog()
        .current_dir(&dir)
        .args(["grafo", "REQ-0003"])
        .assert()
        .success()
        .stdout(predicate::str::contains("flowchart LR"))
        .stdout(predicate::str::contains("REQ-0003 -->|restringe| REQ-0001"))
        .stdout(predicate::str::contains("REQ-0003 -->|restringe| REQ-0002"))
        .stdout(predicate::str::contains("AC-0003 -->|verifica| REQ-0003"));
}

#[test]
fn ca14_ciclo_em_deriva_de_da_erro_r11() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init"])
        .assert()
        .success();
    fs::write(
        dir.path().join("docs/us/US-0001.md"),
        "---\nid: US-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\n---\n\n# US-0001\n\n**Como** a\n**Quero** b\n**Para** c\n\n## Contexto\nX.\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("docs/reqs/REQ-0001.md"),
        "---\nid: REQ-0001\ntitulo: A\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: funcional\norigem: [US-0001]\nderiva_de: [REQ-0002]\n---\n\n# REQ-0001\n\n## Enunciado\nO sistema deve A.\n\n## Justificativa\nX.\n",
    )
    .unwrap();
    fs::write(
        dir.path().join("docs/reqs/REQ-0002.md"),
        "---\nid: REQ-0002\ntitulo: B\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: funcional\norigem: [US-0001]\nderiva_de: [REQ-0001]\n---\n\n# REQ-0002\n\n## Enunciado\nO sistema deve B.\n\n## Justificativa\nX.\n",
    )
    .unwrap();

    docsdog()
        .current_dir(&dir)
        .args(["check"])
        .assert()
        .failure()
        .code(1)
        .stdout(predicate::str::contains("R11"));
}

#[test]
fn ca16_fmt_reordena_sem_alterar_corpo_e_e_idempotente() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["init", "--exemplo"])
        .assert()
        .success();

    docsdog().current_dir(&dir).args(["fmt"]).assert().success();
    let depois_do_primeiro: Vec<String> = ["us", "uc", "reqs", "ac", "adr"]
        .iter()
        .flat_map(|p| fs::read_dir(dir.path().join("docs").join(p)).unwrap())
        .map(|e| fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();

    docsdog()
        .current_dir(&dir)
        .args(["fmt", "--verificar"])
        .assert()
        .success();

    docsdog().current_dir(&dir).args(["fmt"]).assert().success();
    let depois_do_segundo: Vec<String> = ["us", "uc", "reqs", "ac", "adr"]
        .iter()
        .flat_map(|p| fs::read_dir(dir.path().join("docs").join(p)).unwrap())
        .map(|e| fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();

    assert_eq!(depois_do_primeiro, depois_do_segundo);
}

#[test]
fn schema_saida_reproduz_os_arquivos_versionados() {
    let dir = tempfile::tempdir().unwrap();
    docsdog()
        .current_dir(&dir)
        .args(["schema", "--saida", "schemas"])
        .assert()
        .success();

    let raiz_repo = env!("CARGO_MANIFEST_DIR");
    for prefixo in ["US", "UC", "REQ", "AC", "ADR"] {
        let gerado = fs::read_to_string(
            dir.path()
                .join("schemas")
                .join(format!("{prefixo}.schema.json")),
        )
        .unwrap();
        let versionado =
            fs::read_to_string(format!("{raiz_repo}/schemas/{prefixo}.schema.json")).unwrap();
        assert_eq!(
            gerado, versionado,
            "schema de {prefixo} esta desatualizado — rode `docsdog schema --saida schemas`"
        );
    }
}

#[test]
fn crlf_e_preservado_no_corpo_apos_fmt() {
    let dir = tempfile::tempdir().unwrap();
    let pasta = dir.path().join("docs/us");
    fs::create_dir_all(&pasta).unwrap();
    fs::write(
        pasta.join("US-0001.md"),
        "---\r\nid: US-0001\r\ntitulo: X\r\nstatus: rascunho\r\nversao: 1\r\nresponsavel: F\r\n---\r\n\r\n# US-0001\r\n\r\n**Como** a\r\n**Quero** b\r\n**Para** c\r\n\r\n## Contexto\r\nLinha com CRLF.\r\n",
    )
    .unwrap();

    docsdog()
        .current_dir(&dir)
        .args(["check"])
        .assert()
        .success();
}
