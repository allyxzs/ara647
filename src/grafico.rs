//! Gráfico SVG determinístico gerado pelo próprio agente (demo):
//! entradas por fonte virando a agenda fundida, como abas da agenda.

use crate::nucleo;

pub fn grafico_svg() -> String {
    let r = nucleo::demo();
    // Entradas por fonte na demo: celular 3, gmail 3, trabalho 2.
    let barras_dados: Vec<(&str, usize, &str)> = vec![
        ("celular (vCard)", 3, "#7a4a2b"),
        ("gmail (CSV)", 3, "#a9743f"),
        ("trabalho (vCard)", 2, "#c99a5b"),
        ("agenda fundida", r.contatos.len(), "#4a3220"),
        ("duplicados fundidos", r.duplicados_fundidos(), "#2e7d6b"),
        ("conflitos", r.conflitos.len(), "#b5533c"),
    ];
    let maior = barras_dados.iter().map(|b| b.1).max().unwrap_or(1).max(1);
    let mut barras = String::new();
    let mut y = 108;
    for (nome, valor, cor) in &barras_dados {
        let largura = 400 * valor / maior;
        barras.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-size=\"15\" fill=\"#3a2a1a\">{nome}</text>\
             <rect x=\"230\" y=\"{y}\" width=\"{largura}\" height=\"22\" rx=\"4\" fill=\"{cor}\"/>\
             <text x=\"{}\" y=\"{}\" font-size=\"15\" fill=\"#3a2a1a\">{valor}</text>\n",
            y + 16,
            242 + largura,
            y + 16
        ));
        y += 38;
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"400\" \
         viewBox=\"0 0 760 400\" font-family=\"Georgia, serif\">\n\
         <rect width=\"760\" height=\"400\" fill=\"#f3e9d2\"/>\n\
         <rect x=\"0\" y=\"0\" width=\"26\" height=\"400\" fill=\"#5d3b22\"/>\n\
         <text x=\"40\" y=\"46\" font-size=\"24\" fill=\"#3a2a1a\">ARA 647 — Sincronizador de Contatos</text>\n\
         <text x=\"40\" y=\"76\" font-size=\"15\" fill=\"#7a6a52\">demo local: {} entradas de {} fontes · \
         {} contatos após a fusão · {} passos no plano</text>\n\
         {barras}</svg>\n",
        r.entradas,
        r.fontes.len(),
        r.contatos.len(),
        r.plano.len()
    )
}
