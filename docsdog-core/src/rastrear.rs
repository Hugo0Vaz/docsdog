//! Indice de relacoes (saida + inversos calculados), fecho transitivo e
//! deteccao de ciclos — a base comum de `impacto`, `grafo`, `trace` e de R11.

use std::collections::{HashMap, HashSet, VecDeque};

use crate::modelo::{Documento, relacao_por_campo};

/// Uma aresta do grafo de artefatos: `campo` e o nome da relacao percorrida
/// (direto ou o seu inverso) e `alvo` o ID do outro extremo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Aresta<'a> {
    pub campo: &'static str,
    pub alvo: &'a str,
}

/// Grafo de relacoes entre todos os `Documento`s carregados: para cada ID,
/// as arestas de saida (declaradas no front matter) e de entrada (inversos
/// calculados — nunca escritos a mao, §4.1).
#[derive(Debug, Default)]
pub struct IndiceRelacoes<'a> {
    saida: HashMap<&'a str, Vec<Aresta<'a>>>,
    entrada: HashMap<&'a str, Vec<Aresta<'a>>>,
}

impl<'a> IndiceRelacoes<'a> {
    pub fn construir(docs: &'a [Documento]) -> Self {
        let mut indice = IndiceRelacoes::default();
        for doc in docs {
            for (campo, ids) in doc.front_matter.relacoes_saida() {
                let Some(def) = relacao_por_campo(campo) else {
                    continue;
                };
                for alvo in ids {
                    indice
                        .saida
                        .entry(doc.id())
                        .or_default()
                        .push(Aresta { campo, alvo });
                    indice.entrada.entry(alvo).or_default().push(Aresta {
                        campo: def.inverso,
                        alvo: doc.id(),
                    });
                    if def.simetrica {
                        // Relacao simetrica (ex.: conflita_com): a aresta tambem existe no
                        // sentido contrario, como saida do alvo.
                        indice.saida.entry(alvo).or_default().push(Aresta {
                            campo,
                            alvo: doc.id(),
                        });
                        indice.entrada.entry(doc.id()).or_default().push(Aresta {
                            campo: def.inverso,
                            alvo,
                        });
                    }
                }
            }
        }
        indice
    }

    /// Relacoes declaradas pelo proprio artefato `id` (campo -> IDs destino).
    pub fn saida<'s>(&'s self, id: &str) -> &'s [Aresta<'a>] {
        self.saida.get(id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Inversos calculados que apontam para `id` (campo inverso -> IDs de origem).
    pub fn entrada<'s>(&'s self, id: &str) -> &'s [Aresta<'a>] {
        self.entrada.get(id).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Fecho transitivo a montante de `id`: tudo que `id` referencia, direta
    /// ou indiretamente, seguindo as arestas de saida (T-21).
    pub fn fecho_montante(&self, id: &str) -> Vec<&'a str> {
        self.fecho(id, |i, atual| i.saida(atual))
    }

    /// Fecho transitivo a jusante de `id`: tudo que referencia `id`, direta
    /// ou indiretamente — o que pode ser afetado se `id` mudar (T-20).
    pub fn fecho_jusante(&self, id: &str) -> Vec<&'a str> {
        self.fecho(id, |i, atual| i.entrada(atual))
    }

    fn fecho(
        &self,
        id: &str,
        vizinhos: impl for<'s> Fn(&'s Self, &str) -> &'s [Aresta<'a>],
    ) -> Vec<&'a str> {
        let mut visitados = HashSet::new();
        let mut fila = VecDeque::new();
        let mut resultado = Vec::new();

        for aresta in vizinhos(self, id) {
            if visitados.insert(aresta.alvo) {
                fila.push_back(aresta.alvo);
            }
        }
        while let Some(atual) = fila.pop_front() {
            resultado.push(atual);
            for aresta in vizinhos(self, atual) {
                if visitados.insert(aresta.alvo) {
                    fila.push_back(aresta.alvo);
                }
            }
        }
        resultado
    }
}

/// Encontra um ciclo em um subconjunto de campos (tipicamente os
/// self-referenciais: `deriva_de`, `depende_de`, `substitui` — R11). Retorna
/// o primeiro ciclo encontrado como a sequencia de IDs que o compoe, ou
/// `None` se o (sub)grafo restrito a esses campos for aciclico.
pub fn encontrar_ciclo<'a>(
    indice: &IndiceRelacoes<'a>,
    docs: &'a [Documento],
    campos: &[&str],
) -> Option<Vec<&'a str>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Cor {
        Branco,
        Cinza,
        Preto,
    }

    fn visitar<'a>(
        atual: &'a str,
        indice: &IndiceRelacoes<'a>,
        campos: &[&str],
        cores: &mut HashMap<&'a str, Cor>,
        pilha: &mut Vec<&'a str>,
    ) -> Option<Vec<&'a str>> {
        cores.insert(atual, Cor::Cinza);
        pilha.push(atual);

        for aresta in indice.saida(atual) {
            if !campos.contains(&aresta.campo) {
                continue;
            }
            match cores.get(aresta.alvo).copied().unwrap_or(Cor::Branco) {
                Cor::Branco => {
                    if let Some(ciclo) = visitar(aresta.alvo, indice, campos, cores, pilha) {
                        return Some(ciclo);
                    }
                }
                Cor::Cinza => {
                    let inicio = pilha.iter().position(|&id| id == aresta.alvo).unwrap_or(0);
                    let mut ciclo: Vec<&str> = pilha[inicio..].to_vec();
                    ciclo.push(aresta.alvo);
                    return Some(ciclo);
                }
                Cor::Preto => {}
            }
        }

        pilha.pop();
        cores.insert(atual, Cor::Preto);
        None
    }

    let mut cores = HashMap::new();
    let mut pilha = Vec::new();
    for doc in docs {
        if cores.get(doc.id()).copied().unwrap_or(Cor::Branco) == Cor::Branco
            && let Some(ciclo) = visitar(doc.id(), indice, campos, &mut cores, &mut pilha)
        {
            return Some(ciclo);
        }
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::carregar::carregar_diretorio;
    use std::fs;

    fn carregar_fixture(arquivos: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (caminho, conteudo) in arquivos {
            let caminho_completo = dir.path().join(caminho);
            fs::create_dir_all(caminho_completo.parent().unwrap()).unwrap();
            fs::write(&caminho_completo, conteudo).unwrap();
        }
        dir
    }

    fn docs_de(dir: &tempfile::TempDir) -> Vec<Documento> {
        carregar_diretorio(dir.path())
            .into_iter()
            .map(Result::unwrap)
            .collect()
    }

    const US: &str =
        "---\nid: US-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\n---\ncorpo\n";
    const UC: &str = "---\nid: UC-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\natores:\n  primario: U\nhistorias: [US-0001]\n---\ncorpo\n";
    const REQ: &str = "---\nid: REQ-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: funcional\norigem: [UC-0001]\n---\ncorpo\n";
    const AC: &str = "---\nid: AC-0001\ntitulo: X\nstatus: aprovado\nversao: 1\nresponsavel: F\nverifica: [REQ-0001]\n---\ncorpo\n";

    #[test]
    fn fecho_jusante_de_us_alcanca_uc_req_e_ac() {
        let dir = carregar_fixture(&[
            ("us/US-0001.md", US),
            ("uc/UC-0001.md", UC),
            ("reqs/REQ-0001.md", REQ),
            ("ac/AC-0001.md", AC),
        ]);
        let docs = docs_de(&dir);
        let indice = IndiceRelacoes::construir(&docs);
        let mut jusante = indice.fecho_jusante("US-0001");
        jusante.sort();
        assert_eq!(jusante, vec!["AC-0001", "REQ-0001", "UC-0001"]);
    }

    #[test]
    fn fecho_montante_de_ac_alcanca_req_uc_e_us() {
        let dir = carregar_fixture(&[
            ("us/US-0001.md", US),
            ("uc/UC-0001.md", UC),
            ("reqs/REQ-0001.md", REQ),
            ("ac/AC-0001.md", AC),
        ]);
        let docs = docs_de(&dir);
        let indice = IndiceRelacoes::construir(&docs);
        let mut montante = indice.fecho_montante("AC-0001");
        montante.sort();
        assert_eq!(montante, vec!["REQ-0001", "UC-0001", "US-0001"]);
    }

    #[test]
    fn entrada_calcula_inverso_origina() {
        let dir = carregar_fixture(&[
            ("us/US-0001.md", US),
            ("uc/UC-0001.md", UC),
            ("reqs/REQ-0001.md", REQ),
        ]);
        let docs = docs_de(&dir);
        let indice = IndiceRelacoes::construir(&docs);
        let entrada = indice.entrada("UC-0001");
        assert!(
            entrada
                .iter()
                .any(|a| a.campo == "origina" && a.alvo == "REQ-0001")
        );
    }

    #[test]
    fn ciclo_em_deriva_de_e_detectado() {
        let req_a = "---\nid: REQ-0001\ntitulo: A\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: funcional\norigem: [US-0001]\nderiva_de: [REQ-0002]\n---\ncorpo\n";
        let req_b = "---\nid: REQ-0002\ntitulo: B\nstatus: aprovado\nversao: 1\nresponsavel: F\ntipo: funcional\norigem: [US-0001]\nderiva_de: [REQ-0001]\n---\ncorpo\n";
        let dir = carregar_fixture(&[
            ("us/US-0001.md", US),
            ("reqs/REQ-0001.md", req_a),
            ("reqs/REQ-0002.md", req_b),
        ]);
        let docs = docs_de(&dir);
        let indice = IndiceRelacoes::construir(&docs);
        let ciclo = encontrar_ciclo(&indice, &docs, &["deriva_de", "depende_de", "substitui"]);
        assert!(ciclo.is_some());
    }

    #[test]
    fn sem_ciclo_quando_grafo_e_aciclico() {
        let dir = carregar_fixture(&[
            ("us/US-0001.md", US),
            ("uc/UC-0001.md", UC),
            ("reqs/REQ-0001.md", REQ),
        ]);
        let docs = docs_de(&dir);
        let indice = IndiceRelacoes::construir(&docs);
        let ciclo = encontrar_ciclo(&indice, &docs, &["deriva_de", "depende_de", "substitui"]);
        assert!(ciclo.is_none());
    }
}
