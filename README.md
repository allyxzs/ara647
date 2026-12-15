# ARA 647 — Sincronizador de Contatos

![Demonstração do ARA 647](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="Logo: agenda de couro com abas alfabéticas A, B e C">

**Agenda de contatos igual em todos os serviços — a agenda telefônica de couro com abas alfabéticas que funde celular, Gmail e trabalho sem sair da sua máquina.**

O ARA 647 lê exportações locais de contatos — vCard (`.vcf`) e CSV — de
várias fontes, normaliza telefones e e-mails, funde os duplicados,
aponta os conflitos e monta o plano de sincronização: o que criar e o
que atualizar em cada fonte para todas ficarem iguais. É uma
ferramenta local e determinística em Rust, só com a biblioteca
padrão — nenhuma crate externa, nenhuma nuvem, nenhuma senha pedida.

## O que ele faz

- **Leitura de várias fontes** — vCard 2.1/3.0/4.0 (`FN`, `TEL`,
  `EMAIL`, `ORG`, `REV`, com linhas desdobradas) e CSV com cabeçalho
  (`nome,telefone,email,organizacao,atualizado`, aceita sinônimos em
  inglês e vários telefones/e-mails separados por `;`).
- **Normalização** — telefone vira E.164 (`(11) 98765-4321` →
  `+5511987654321`; sem DDD é descartado por segurança) e e-mail vai
  para minúsculas validado.
- **Fusão de duplicados** — mesmo telefone, mesmo e-mail ou mesmo
  nome (sem acento/caixa) juntam as cópias numa ficha só, com todas
  as fontes registradas.
- **Conflitos honestos** — organizações divergentes, mesmo canal com
  nomes diferentes e possível homônimo (telefone e e-mail sem
  interseção entre fontes) são listados para você conferir, nunca
  resolvidos no escuro.
- **Plano de sincronização** — para cada contato × fonte: `criar`,
  `atualizar (faltam: …)` ou `já está igual`.
- **Exportação vCard 3.0** da agenda fundida, para importar onde
  quiser.
- **Privacidade** — campos `NOTE` do vCard são ignorados de
  propósito (podem conter segredos) e nada é enviado a serviço
  algum: aplicar o plano em cada serviço é passo seu, com as suas
  credenciais fora daqui.

## Demonstração (valores conferidos)

```console
$ ./bin/ara647 demo
ARA 647 · Sincronizador de Contatos (referência 2026-12-15)
Fontes: celular, gmail, trabalho · entradas: 8 · contatos após fusão: 5 · duplicados fundidos: 3

Agenda fundida:
  Ana Souza — +5511987654321 · ana.souza@exemplo.com, ana@exemplo.com · fontes: celular, gmail, trabalho
  Bruno Lima — +5521976543210 · bruno@exemplo.com · fontes: celular, gmail
  Carla Mendes — +553134567890 · carla@exemplo.com · fontes: celular
  Diego Prado — sem telefone · diego@exemplo.com · fontes: gmail
  Elisa Rocha — +5541998761234 · elisa@exemplo.com · fontes: trabalho

Conflitos (1):
  ⚠ organizações divergentes para Ana Souza: Estúdio Luz × Luz & Prado
```

A demo embutida (offline, dados fictícios, referência 2026-12-15) lê
**8 entradas** de **3 fontes** (celular vCard, gmail CSV, trabalho
vCard) e funde para **5 contatos**, com **3 duplicados fundidos**,
**1 conflito** (a organização da Ana diverge) e um plano de **15
passos** (7 criações, 4 atualizações e 4 "já está igual").

![Interface: agenda de couro com abas alfabéticas](assets/print.png)

![Gráfico da demo](assets/grafico.svg)

## Como rodar

Pré-requisito: Rust (cargo) instalado. Sem dependências externas.

```console
$ ./bin/ara647 demo
$ ./bin/ara647 fundir exemplo/celular.vcf exemplo/gmail.csv exemplo/trabalho.vcf
$ ./bin/ara647 fundir --json exemplo/celular.vcf exemplo/gmail.csv
$ ./bin/ara647 exportar exemplo/celular.vcf exemplo/gmail.csv > agenda.vcf
$ ./bin/ara647 serve            # http://127.0.0.1:6470
$ ./bin/ara647 --version
```

Nos comandos `fundir`/`exportar`, o nome de cada fonte é o nome do
arquivo sem extensão (`celular`, `gmail`, `trabalho` nos exemplos).

## Interface web

`serve` abre a **agenda telefônica de couro** em
`http://127.0.0.1:6470`: capa marrom com lombada e argolas douradas,
página pautada creme e **abas alfabéticas clicáveis** na lateral que
filtram pela inicial do nome. Dá para colar outras fontes em seções
`=== fonte: nome (vcard)` ou `=== fonte: nome (csv)` e fundir na hora.

## API JSON (só 127.0.0.1:6470)

| Rota | Método | O que faz |
| --- | --- | --- |
| `/api/health` | GET | `{"ok":true,"agente":"ara647","porta":6470}` |
| `/api/demo` | GET | resultado completo da demo (contatos, conflitos, plano) |
| `/api/fundir` | POST | corpo em seções `=== fonte: nome (vcard\|csv)`; devolve o mesmo JSON |

## Testes

```console
$ make check   # cargo test + gráfico byte a byte + demo/fundir/exportar nos exemplos
```

São 10 testes de integração cobrindo os valores conferidos da demo,
normalização de telefone/e-mail/nome, fusão, conflitos (homônimo,
nomes diferentes), `NOTE` ignorada, CSV com aspas, erros descritivos,
roundtrip da exportação vCard, gráfico determinístico, a página da
agenda e o servidor (health/demo/POST/página/erro). Demo, testes e CI
são 100% offline.

## Privacidade

Tudo roda em `127.0.0.1`, sem rede externa, sem telemetria e sem
contas. Seus contatos nunca saem da máquina; o ARA 647 só lê os
arquivos que você indicar e devolve agenda, conflitos e plano.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).

Família ARA 6xx · Automação & Integrações.
