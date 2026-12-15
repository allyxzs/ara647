# Changelog

## 1.0.0 — 2026-12-15

- Primeira versão do ARA 647 Sincronizador de Contatos: lê vCard e
  CSV de várias fontes locais, normaliza telefone (E.164) e e-mail,
  funde duplicados por telefone/e-mail/nome, aponta conflitos
  (organizações divergentes, nomes diferentes, possível homônimo) e
  monta o plano de sincronização criar/atualizar por fonte, com
  exportação vCard 3.0 e interface web em 127.0.0.1:6470 (agenda
  telefônica de couro com abas alfabéticas).
- Demo e testes 100% offline; nenhum serviço é acessado e nenhuma
  senha é pedida; campos NOTE do vCard são ignorados.
