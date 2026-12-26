# Tratados e acordos

Estado: **desenho** (fase 4, etapa 1). Nada aqui roda no tick. O contrato atual de 1925
(`diplomacy.rs`, `data/scenario/1925/diplomacy.ron`, `diplomacy.pt-BR.md`) descreve tratados
como fatos datados com um tipo; este documento troca o tipo por **cláusulas** e diz o que cada
cláusula faz no mundo. As decisões abertas estão na seção 15, à espera do dono.

Princípios, os de sempre (`architecture.pt-BR.md`): **causa visível, pouco sorteio, mesmas
regras para a IA e para o jogador, determinismo.** Nenhum acordo entra por data: as datas reais
são referência para o placar.

Referência de qualidade, não de conteúdo: a negociação como troca de cláusulas lembra a de
outros jogos de estratégia, mas os nomes, a lista de cláusulas, os números e os textos daqui
saem dos acordos reais do século (seção 2) e das regras deste jogo. Por isso o arquivo de dados
se chama `clauses.ron` e o tipo, `Clause`: é o nome jurídico (cláusula, artigo de tratado), sem o
vocabulário de nenhum jogo.

## 1. A ideia em uma frase

Um acordo é **um conjunto de cláusulas, cada uma com quem dá e quem recebe**, assinado por partes
que o aprovaram por dentro, com prazo, condição de vigência e um teste medido de cumprimento. Paz,
independência, reconhecimento, sujeição e aliança não são tipos de tratado: são acordos com certas
cláusulas.

## 2. O que os acordos do século ensinam

Os casos e as fontes estão na seção 16. O que o desenho tira deles:

1. **O calendário é o objeto da negociação, não o total.** A reparação alemã foi refeita quatro
   vezes em treze anos (Londres 1921, Dawes 1924, Young 1929, Hoover 1931, Lausanne 1932): o que
   mudou foi a anuidade, o prazo, a parte adiável e a moratória. A dívida entre Estados precisa de
   calendário próprio, revisável por outro acordo. (Detalhe na seção 5.)
2. **O gargalo era transferir divisas, não arrecadar.** O Plano Dawes protegia a transferência:
   o agente só convertia marcos em moeda estrangeira quando o câmbio aguentava. Vira um parâmetro
   da cláusula de dívida.
3. **A dívida nasce com a independência e com o reconhecimento.** O Haiti pagou à França pelo
   reconhecimento (1825); a Indonésia aceitou parte da dívida colonial na Mesa Redonda de Haia
   (1949) e a repudiou em 1956; as Filipinas (1946) e a Argélia (Evian, 1962) nasceram com
   comércio, moeda e bases presos ao antigo dono.
4. **Sujeição é escada de cláusulas, não estado binário.** Os domínios britânicos perderam o
   vínculo cláusula por cláusula, cada um na sua data (Westminster 1931, adotado pela Austrália em
   1942 e pela Nova Zelândia em 1947; apelações ao Conselho Privado cortadas de 1933 a 2004).
   Iraque (1932) e Egito (1922) viraram soberanos mantendo bases, trânsito e aliança.
5. **O súdito saiu quando o suserano estava em crise ou em guerra, e quando não havia tropa
   dele em casa.** Cuba (Depressão, 1934), Iraque e Austrália (Segunda Guerra), Europa do Leste
   (falência soviética, 1989–91). A Iugoslávia, sem tropas soviéticas, saiu em 1948; Hungria
   (1956) e Tchecoslováquia (1968), com tropas, não.
6. **Quem sai precisa de patrono ou de folga.** A Iugoslávia teve ajuda americana; o Egito de
   1956, a pressão americana sobre o Reino Unido.
7. **Reconhecimento é ato de cada Estado, contável.** Quem reconhecia a República da China caiu
   de 71 Estados (1969) para 23 (1986) e 12 (hoje), em ondas depois de um gatilho (ONU 1971, EUA
   1979). Não reconhecer custou pouco (Manchukuo) até muitos reconhecerem ao mesmo tempo
   (Hallstein, 1969–72).
8. **Acordo tem prazo, renovação tácita e aviso de denúncia.** Molotov–Ribbentrop 10 anos + 5,
   OTAN denunciável depois de 20 anos com 1 de aviso, Varsóvia 20 + 10, Montreux 20 anos e 2 de
   aviso. São parâmetros da cláusula, não enfeite.
9. **Promessa sem sanção quebra quando o equilíbrio medido muda** (não agressão polaco-soviética
   de 1932, rompida em 1939; Locarno, rompido com a Renânia em 1936). O jogo não pune a quebra por
   "honra": registra a quebra, dá causa ao outro lado e encarece a próxima promessa.
10. **Aprovação interna decide.** O Senado americano recusou Versalhes; a ratificação é um passo
    com custo político à vista.
11. **União monetária dura enquanto quem garante a conversão aguenta** (franco CFA com a conta no
    Tesouro francês; União Latina morta pela inflação da guerra; área da libra encolhendo a cada
    desvalorização).
12. **Cessão paga acontece com vendedor apertado** (Alasca depois da Crimeia, Ilhas Virgens sob
    risco de guerra). O preço é o que a conta de cada lado aceita, não um valor tabelado.
13. **Dívida declarada e dívida exigível se separam.** Dos 132 bilhões de 1921, só os 50 bilhões
    dos títulos A e B eram cobráveis; os C eram política. A cláusula de dívida tem parte nominal.
14. **Executar pela força custa.** O Ruhr rendeu cerca de 900 milhões de marcos-ouro, quase tudo
    gasto na própria ocupação. A ocupação como garantia tem custo para quem ocupa, medido.
15. **Limite de armas é razão entre as partes** (5:5:3 em Washington, 35 % em 1935), e a corrida
    continua nas categorias sem teto. O teto da cláusula pode ser absoluto ou relativo à outra parte.

## 3. O acordo

```text
Treaty
  key            chave estável (texto: treaty-<key> nos .ftl; acordo novo: id numérico)
  sides          lados; cada lado é uma lista de países (multilateral: Locarno tem 5)
  clauses        lista de Clause (seção 4), cada uma com giver e receiver (lados)
  signed         data da assinatura (proposta aceita pelos governos)
  in_force       data em que vigora (ratificação de todos; seção 8)
  term           Fixed(anos) | UntilCondition | Indefinite
  renewal        None | Tacit(anos)                 renova se ninguém denunciar
  notice         anos de aviso para denunciar (0: não se denuncia antes do prazo)
  conditions     predicados medidos de fim (ex.: ocupação termina quando a dívida X cair abaixo
                 de Y); os mesmos predicados dos movimentos e do trilho histórico
  status         Proposed | Signed | InForce | Suspended(cláusulas) | Ended(motivo)
  record         registro: quem propôs, contrapropostas, votos internos, quebras
```

- **Cláusula é o átomo, acordo é o envelope.** Prazo e aviso valem para o acordo inteiro; uma
  cláusula pode ter prazo próprio menor (a evacuação da Renânia por zonas, o depósito de reservas
  do CFA que caiu de 100 % a 65 % e 50 %).
- **Cláusula de execução única** age na entrada em vigor e fica no registro (ceder estados, criar
  país, criar dívida, pagar). **Cláusula contínua** vale enquanto o acordo vigora e tem teste
  mensal de cumprimento (tarifa, limite de frota, base, tributo, sujeição).
- **Uma cláusula, um teste.** Toda cláusula contínua declara o que mede para saber se está sendo
  cumprida; a quebra é o teste falhar, não um evento (seção 9).
- **Estado salvo:** o livro de dívidas fica em `Economy::ledger` (é dinheiro, servido no passo da
  moeda); acordos, reconhecimento e reputação em `GameWorld::treaties` quando entrarem (
  reputação), com `#[serde(default)]`; só entra no hash quando não está vazio, como a fronteira.

## 4. Catálogo de cláusulas

Arquivo `data/diplomacy/clauses.ron`: uma linha por tipo de cláusula, com os parâmetros e seus
limites, o que lê e escreve, o teste de cumprimento, quem dentro do país se importa (seção 8) e o
que precisa de outras frentes. O código tem um `enum ClauseKind` com a mecânica; o arquivo dá os
limites, os pesos e os textos. Esboço:

```ron
(
    key: "debt",
    once: true,
    params: [
        (key: "amount", unit: Reference, min: 0),
        (key: "currency", kind: Currency),          // do devedor, do credor ou de referência
        (key: "rate", unit: PercentYear, min: 0, max: 15),
        (key: "years", unit: Years, min: 1, max: 99),
        (key: "deferrable", unit: Share, min: 0, max: 1000),   // parte adiável (Young)
        (key: "transfer_cap", unit: ShareOfRevenue, min: 0, max: 1000, optional: true), // Dawes
        (key: "pledge", kind: Revenue, optional: true),     // receita dada em garantia (alfândega)
        (key: "contingent", unit: Reference, min: 0, optional: true), // parte nominal (títulos C)
    ],
    test: ServicePaid,
    concerns: [("taxpayers", -2), ("creditor_treasury", 3)],
    source: "Versalhes art. 231–232; Plano Dawes 1924; Plano Young 1929 (seção 16)",
)
```

### Execução única

| Cláusula | O que faz | Lê | Escreve | Precisa de |
|---|---|---|---|---|
| `cede_states` | estados passam de um país a outro | estados, dono | `Transfer` da fronteira | fronteiras parte B |
| `release_country` | estados viram país novo, independente ou súdito | catálogo de candidatos | `Secede` | parte B |
| `union` | um país se junta a outro | — | `Annex` | parte B |
| `debt` | cria dívida do devedor e o crédito igual do credor, com calendário | câmbio, taxa mundial | livro de dívidas (seção 5) | `DebtTerm` da parte B |
| `assume_debt` | um país assume dívida que já existe de outro (sucessão, colônia que leva o empréstimo colonial) | livro, `Money` | livro, `Money` | `DebtTerm` |
| `revise_debt` | muda calendário, juro, parte adiável ou perdoa (moratória, Lausanne) | livro | livro | só o credor dá |
| `payment` | pagamento à vista do Tesouro de um ao outro (compra de território, indenização) | Tesouro | Tesouro | — |
| `techniques` | técnicas levadas ou entregues | pesquisa | `TechniqueTerm` | parte B |

### Contínuas

| Cláusula | O que faz | Teste de cumprimento | Precisa de |
|---|---|---|---|
| `recognition` | reconhece o Estado (e, opcional, a fronteira atual) | — (é uma relação; seção 6) | nada |
| `non_aggression` | promete não iniciar crise nem guerra contra o outro | nenhum degrau da escada contra ele | escada de crise (fase 5) |
| `defence` | entra se o outro for atacado (`casus foederis`), mútua ou de um lado só (garantia) | entrou quando chamado | guerra (fase 5) |
| `consultation` | consulta antes de agir numa região | — | guerra (fase 5) |
| `border_guarantee` | garante uma fronteira de terceiros (Locarno) | entrou quando a fronteira foi violada | guerra (fase 5) |
| `demilitarized` | estados sem tropa nem fortificação | forças nos estados = 0 | forças no tick (fase 5) |
| `arms_limit` | teto de frota, de exército ou razão entre partes; modo de verificação | forças ≤ teto | forças no tick (fase 5) |
| `base` | uma parte mantém base e guarnição em estado da outra; renda anual | base existe | forças (fase 5); `sea_zones.ron` `holders` já é a forma do dado |
| `passage` | trânsito de forças, ou regime de estreito (aberto, teto, fechado na guerra) | — | mar (fase 5) |
| `occupation` | ocupa estados como garantia, até condição | condição do acordo | guerra (fase 5) |
| `tariff_cap` | teto da tarifa de uma parte sobre a outra (tratado desigual, nação mais favorecida) | tarifa aplicada ≤ teto | tarifa no comércio (fase 4) |
| `tariff_preference` | margem de preferência entre as partes | margem aplicada | tarifa no comércio |
| `customs_union` | mercado comum com tarifa externa única; receita repartida | tarifas iguais | tarifa no comércio |
| `currency_peg` | moeda de uma parte presa à da outra; depósito de reservas | regime em vigor | regime monetário (fase 4) |
| `monetary_union` | moeda comum | — | regime monetário |
| `capital_protection` | não expropriar sem pagar; capital de uma parte entra com a lei da outra | expropriação sem pagamento = quebra | `foreign_capital.rs` |
| `tribute` | pagamento anual de uma parte à outra (renda de base, contribuição do súdito) | pago | livro de pagamentos |
| `foreign_policy` | uma parte não assina acordo sem a outra (Platt art. I, protetorado) | acordo assinado sem consentimento | — |
| `intervention` | uma parte pode impor lei ou governo à outra (Platt art. III, Brejnev) | — (é direito, não dever) | política |
| `minorities` | proteção de uma comunidade num país (tratados de minorias de 1919) | lei dirigida contra a comunidade | comunidades nos pops |
| `troops_quota` | uma parte põe tropas à disposição da outra | contingente entregue | guerra (fase 5) |

Cláusula que depende de frente que ainda não existe **pode ser assinada e fica dormente**: está
no acordo, aparece na tela com "sem efeito até a fase 5", não tem teste. Assim os tratados de 1925
(Washington, Locarno) entram inteiros desde já.

**A frente `War` acorda com a chave `war`:** com ela, o catálogo das regras marca a guerra como
viva (`ClauseCatalogue::war_live`, `treaty_table::Inputs::with`), e as cláusulas de guerra
(`defence`, `military_cooperation`, `arms_limit` e as outras com `needs: [War]`) entram na conta da
mesa e da IA. Hoje o catálogo só lhes dá preço de soberania, pago por quem dá. Exemplo
(`tests/treaty_war_front.rs`): a União Soviética que dá à Alemanha cooperação militar e defesa
cede 2,5 bilhões em soberania por cláusula, e a Alemanha que recebe não tem linha. Sem a chave,
a mesa fica como antes: as cláusulas dormem e valem zero. **Dependência:** o valor para quem recebe
uma cláusula de guerra (segurança, ameaça da IA5) não tem preço no catálogo.

## 5. Dívida entre Estados

### O que existe hoje

`econ/money.rs`: o Estado deve em casa (`debt_home`), ao banco central (`debt_bank`), no exterior
em moeda própria (`debt_abroad`) e em moeda estrangeira (`debt_fx`, unidades de referência). O
credor externo é **anônimo**: a poupança ociosa de todos os países compra os títulos, e o
crédito de cada um fica em `foreign_assets` (famílias), recebendo juro e perdendo no calote **pro
rata**. Nenhuma dívida liga um Estado a outro Estado. A dívida de 1925 é igual para todos (25 % do
PIB em casa, 5 % no banco central); as dívidas de guerra ficaram para o cenário.

O desenho das fronteiras (decisões de 2026-11-17, PR #90) já pôs o termo `DebtTerm` (quanto, de
quem, para quem, em que moeda) e um crédito do Tesouro credor, `Money::claims`.

### O que falta: um livro nomeado

A reparação precisa de credor com nome: a moratória Hoover suspendeu pagamentos de uns a outros,
Lausanne perdoou só o que os credores aceitaram, e a força revisionista da Alemanha
(`history-rails.pt-BR.md`) tem como alavanca "perdão, só os credores". Um agregado por país não
diz a quem se deve.

```text
InterstateDebt                       Economy::ledger.debts, em ordem de criação
  id
  debtor, creditor                   índices de país (estáveis; lápide herda pela anexação)
  treaty                             acordo que a criou ou a revisou por último
  currency                           Debtor | Creditor | Reference
  principal                          unidades de referência (como debt_fx)
  rate                               juro anual
  schedule                           anuidade, anos restantes, parte adiável, teto de transferência
  arrears                            atraso acumulado (o que não foi pago na semana)
  suspended_until                    moratória
```

- **Fonte da verdade é o livro.** `Money::claims` (crédito do Tesouro credor) e a parte da dívida
  do devedor que é entre Estados são **somas do livro**, recalculadas, não guardadas duas vezes
  (decisão 1). Assim credor e devedor nunca divergem.
- **Conservação por construção.** Cada linha é uma dívida e um crédito do mesmo número. Criar,
  pagar, revisar, perdoar, inflacionar e dar calote mexem na linha uma vez. O teste soma, para o
  mundo, dívida entre Estados menos créditos entre Estados (= 0) e dinheiro dos Tesouros mais
  fundos mais poupança (igual antes e depois de cada cláusula e de cada semana de serviço).
- **Erosão igual dos dois lados.** A dívida em referência perde com a inflação mundial, como
  `debt_fx` já perde; como é uma linha só, o crédito perde igual.
- **Serviço semanal no mesmo passo de `settle_week`:** juro + amortização pelo calendário, do
  Tesouro do devedor ao Tesouro do credor, na mesma unidade que o empréstimo externo já usa. O
  peso para o devedor sobe com o câmbio real, como `debt_fx_local`.
- **Teto de transferência (Dawes):** com `transfer_cap`, o que passa do teto (parte da receita)
  vai para `arrears` sem ser calote; o atraso paga juro e pesa no prêmio de risco.
- **Calote:** o serviço entre Estados entra na mesma conta do limite de serviço sobre a receita
  (`DEFAULT_LIMIT`). No calote, o corte vale para a dívida de mercado e para o livro, na mesma
  proporção, e cada linha cortada é **quebra da cláusula** com aquele credor (seção 9): é a causa
  que a ocupação do Ruhr teve.
- **Revisão:** só por acordo novo com a cláusula `revise_debt`, que o credor dá. A IA credora
  aceita quando o valor de rever passa o valor esperado de manter (seção 10): moratória antes do
  calote vale mais que metade perdida no calote.
- **Convive com a dívida de mercado, sem misturar.** A dívida anônima de hoje continua sendo o
  crédito de mercado: títulos comprados pela poupança ociosa do mundo, em `debt_abroad` e
  `debt_fx` do devedor e `foreign_assets` das famílias dos credores, pagos e cortados pro rata. O
  livro é só a dívida **de governo a governo** criada por acordo. O devedor vê as duas no orçamento
  (o juro do livro entra em `Budget::interest`, o principal em `Budget::debt`), o prêmio de risco e o
  limite de calote somam as duas, e a operação de fronteira mexe em cada uma pela sua regra (a de
  mercado pela parcela **w**, a do livro pelas funções do livro). A soma mundial fecha com as duas:
  dinheiro dos Tesouros + fundos + poupança + créditos de mercado − dívida de mercado é igual antes
  e depois de cada passo, e o livro soma zero (dívida = crédito) em todo instante.
- **Garantia sobre receita** (`pledge`: alfândega, ferrovias, imposto de consumo, como em Londres
  1921, Dawes e no Haiti): a receita dada em garantia paga o serviço antes de entrar no orçamento.
  Deixa o calote mais difícil e a austeridade mais rápida; é cláusula que o devedor cede (pesa em
  soberania).
- **Parte nominal** (`contingent`, os títulos C de 1921): valor declarado que só vira dívida no
  livro se uma condição medida do acordo for cumprida. Fica no registro do acordo, fora das somas.
- **Graus de calote, cada um medido:** pagamento cheio; atraso (`arrears`); calote parcial pela
  regra de `settle_week`; **repúdio** (o devedor denuncia a cláusula: a linha sai do livro, o
  credor registra a perda inteira e ganha causa). O credor tem a mesma resposta que o mercado já
  tem (exclusão do crédito, como o Johnson Act de 1934) e a causa da seção 9 (o Ruhr de 1923, cujo
  rendimento mal pagou a própria ocupação).
- **Dívidas encadeadas:** um acordo pode ter como condição de vigência outro acordo (Lausanne só
  valeria com o acerto das dívidas com os Estados Unidos, que não veio). Usa as condições da seção 3.
- **Moeda:** `Reference` é o padrão (marco-ouro, dólar-ouro: o valor em ouro da época); `Debtor`
  vira dívida em moeda do devedor, que a inflação dele corrói (o credor perde, conservado);
  `Creditor` segue o câmbio do credor.

## 6. Reconhecimento

- **É uma relação de cada país com cada país**, guardada como lista dos pares que **não** se
  reconhecem (o mundo de 1925 se reconhece quase todo). Exceções de 1925, do cenário: quem não
  reconhecia a URSS (os Estados Unidos até 1933, entre outros) e os casos que a pesquisa do cenário
  achar.
- **País novo nasce reconhecido só por quem assinou o acordo que o criou** (o antigo dono, quando
  liberta; ninguém, quando sai por movimento). Os outros reconhecem um a um, por acordo de duas
  partes com a cláusula `recognition`, que pode vir com outras (o reconhecimento do Haiti veio com
  a dívida).
- **"País não reconhecido" não é um estado guardado:** é derivado, a parcela do PIB mundial que o
  reconhece. A tela mostra os dois números (quantos e quanto do mundo).
- **O que o reconhecimento muda, e só isso:**
  - acordo com quem não reconhece só pode ter a cláusula `recognition` (e cláusulas de execução
    única de troca, como `payment`): sem aliança, sem tarifa, sem base;
  - capital e empréstimo de governo não vão de quem não reconhece para quem não é reconhecido
    (a URSS sem crédito americano até 1933); o mercado anônimo de títulos continua;
  - entrar em organização exige o reconhecimento da maioria dos membros.
- **Duas pretensões ao mesmo Estado** (as duas Chinas, as duas Alemanhas): quem reconhece um como
  governo do todo não reconhece o outro; reconhecer os dois é a cláusula com fronteira
  (`recognition` com `border: true`, o Tratado Básico de 1972). Pretensão é dado do país
  (estados que reivindica), já previsto nos núcleos do catálogo de candidatos.
- **Não reconhecer uma mudança de fronteira** (Stimson, Manchukuo) é a mesma relação aplicada à
  transferência: quem não reconhece continua tratando os estados como do dono anterior para a
  cláusula `border_guarantee` e para a causa de crise. Custa pouco, como custou.

## 7. Súditos

### Graus como feixes de cláusulas

Sujeição é um acordo entre suserano e súdito com um conjunto de cláusulas. O grau é **o nome do
feixe**, não uma regra à parte; tirar uma cláusula muda o grau. Os feixes, com o que o súdito cede:

| Grau | Política externa | Defesa e tropas | Tarifa e comércio | Moeda | Tributo | Leis internas | Exemplo |
|---|---|---|---|---|---|---|---|
| Colônia da coroa (administração separada) | `foreign_policy` | `base` + `troops_quota` | `tariff_preference` | `currency_peg` | `tribute` | `intervention` | Raj |
| Protetorado | `foreign_policy` | `base` | `tariff_cap` | `currency_peg` | — | `intervention` | Marrocos, Kuwait |
| Mandato | `foreign_policy` | `base` | `tariff_cap` (porta aberta) | — | — | `intervention` | Iraque até 1932, Síria |
| Domínio | `consultation` | `defence` | `tariff_preference` | `currency_peg` | — | — | Canadá, Austrália |
| Satélite | `foreign_policy` | `base` + `troops_quota` | `customs_union` ou preferência | — | — | `intervention` | Mongólia, Tuva |
| Protegido (soberano sob tutela) | `foreign_policy` parcial | `base` | — | — | — | `intervention` | Cuba (Platt), Egito, Panamá |

- Os 14 súditos de 1925 (`countries.ron`, `Status::Subject`) têm o feixe do seu grau. **O feixe não
  vira acordo em vigor:** `seed_1925` copia só os tratados com cláusulas escritas, e os 7 tratados
  de sujeição trazem o nome do feixe no lugar delas. As cláusulas do feixe ainda não agem, salvo a
  defesa, com a chave abaixo.
- O vínculo `borders::Subject` (suserano, tipo, desde quando) da parte B continua sendo o ponto de
  leitura (`GameWorld::overlord_of`). O tipo dele passa a ser derivado do feixe em vigor; quando o
  feixe fica vazio, a diplomacia chama `Status` com suserano vazio.

### A defesa devida ao súdito (`overlord_defends`, desligada)

Quando o feixe do grau tem `defence` dada pelo suserano, uma exigência ou uma guerra contra o
súdito chama o suserano para o lado dele, como uma aliança defensiva faria.

- **Quem entra:** vale pelo grau, não por uma lista de tratados. Os cinco graus de país súdito têm
  a cláusula em `clauses.ron`, então são os 14 súditos de 1925 e todo súdito que nasce em jogo
  (secessão, dissolução ou mudança de situação criam protetorado).
- **Até quando:** a regra lê o vínculo do dia (`BordersState::defended`). Independente, o súdito não
  chama ninguém; com outro suserano, chama o novo.
- **Quem não é chamado:** o suserano contra si mesmo e contra outro súdito seu. ESCOLHA DE DESENHO.
- **Uma chamada só:** se um acordo de defesa em vigor já chama o suserano, vale o acordo.
- **Não atender** é quebra de segurança, com causa para o súdito e perda de reputação. A quebra e a
  chamada levam `third::BOND` no lugar do número do acordo.
- **O que não muda:** o alvo de uma exigência continua a pesar só a própria força ao decidir se cede
  (`crisis::force_ratio`), como já faz quem tem aliados.
- **Save:** nada novo. A regra é posta ao criar ou carregar a campanha; um save antigo carregado com
  a chave ligada passa a defender os súditos que tem, dali em diante. Guerra já aberta não chama de
  novo.

#### Medida (2026-12-23): não passou

Perfil rd1 com e sem a chave, 60 anos, 5 pares, critério escrito antes de rodar. Fora do acaso é |t| > 2,8.
**Falhou na expectativa de vida do mundo em 1984, então a chave fica fora do rd1.** Medir de novo depois da medição
conjunta da tensão das agendas com o orçamento de paz da IA (`agenda_tension`, `peace_budget_gap`),
que mexe no poder relativo.

| mundo em 1984 | diferença | t | |
|---|---:|---:|---|
| expectativa de vida | −0,27 % (−0,17 ano) | −3,77 | reprova |
| população | −0,09 % (−4,4 milhões) | −2,73 | passa por pouco |
| PIB | +0,05 % | +0,13 | passa |
| alfabetizados | +0,05 % | +1,57 | passa |

| guerras e exigências (iguais nos 5 pares) | rd1 | com a chave |
|---|---|---|
| China contra a Mongólia: meses de exigência com a URSS do lado do alvo | 0 de 35 | 26 de 26 |
| China contra a Mongólia: desfecho | anexada em nov. de 1933 | igual |
| guerra da China com o Tibete | out. de 1936 | out. de 1931 |
| guerras entre grandes potências | 0 | 0 |

- **A regra chama quem deve, e quem deve não vem.** A URSS é chamada pela Mongólia, mas a IA só honra quando o
  inimigo não tem mais poder que o lado dela, e em 1933 a China tem 3,0 vezes o poder da URSS (371.885 contra
  123.930). Essa razão é assunto da calibração, não desta regra.
- **O Tibete cai cinco anos antes**, porque a Mongólia deixou de ser o alvo mais fácil.
- **A perda de expectativa de vida está quase toda na China** e vai e volta em degraus: −1,10 ano em 1973, −0,03 em
  1975, −0,69 em 1984. Os pontos de pesquisa da China ficam de 3,6 a 9,8 % menores nos anos lidos de 1950 a 1984.
- **Causa, verificada em parte (um par, com a sonda `BF_LIFE`):** as técnicas de medicina chegam à China mais tarde.
  Em janeiro de 1973 e de 1974 o nível de medicina dela é 0,552 e 0,568, contra 0,567 e 0,599 no rd1, e volta a ser
  igual em 1976: é o degrau de 1973–75. Em janeiro de 1984 o nível ainda é igual (0,671), então o degrau de 1984 não
  está provado. Os hospitais ficam de 1 a 3,5 % abaixo de 1960 em diante. A causa da pesquisa menor não foi isolada.

### Como o súdito sai: condições medidas

Três caminhos, nenhum por evento:

1. **Negociado, cláusula por cláusula** (Westminster, Iraque 1932, Platt 1934). O súdito propõe
   tirar cláusulas; o suserano avalia como qualquer acordo (seção 10). O que pesa a favor de soltar
   é medido: custo de manter (base e guarnição pagas pelo Tesouro do suserano), movimento de
   independência no súdito (mobilização, que a política já mede), crise do suserano.
2. **Denúncia unilateral** (Egito 1951, Iugoslávia 1948). O súdito denuncia o feixe ou parte
   dele. Se o **controle** do suserano for menor que a **pressão de saída**, a denúncia vale: o
   acordo acaba, o suserano ganha causa contra o ex-súdito (seção 9) e as cláusulas de dívida
   continuam devidas. Se o controle for maior, a denúncia **vira crise** (fase 5); até a guerra
   existir, a denúncia é recusada e a tela diz quanto falta.
3. **Perda pelo suserano** (Manchukuo 1945): suserano anexado, lápide, ou derrotado numa paz com a
   cláusula `release_country`. Fase 5.

```text
controle do suserano  = guarnição       tropas do suserano no súdito sobre o exército do súdito (fase 5;
                                        antes, a cláusula base conta como guarnição fixa)
                      + dependência     dívida com o suserano / PIB do súdito, parte do comércio
                      − crise           1 − legitimidade do suserano, estresse fiscal, exaustão de guerra
pressão de saída      = mobilização do movimento de independência no súdito
                      + apoio dos grupos de interesse do súdito à saída (postura medida, seção 8)
                      + patrono         um terceiro reconhece e oferece defesa ou crédito
```

Os pesos ficam em `rules.ron`, marcados como escolha de desenho, para o equilíbrio depois da
fase 6. A tela do súdito mostra os termos dos dois lados, como a postura dos grupos já mostra.

**O caso do dono: jogar com a Polônia sob a Rússia e se separar.** O jogador escolhe o súdito
(troca de país, parte B), acompanha os dois números, e age nos termos que são dele: a dívida (paga
ou para de tomar do suserano), o comércio, o movimento (leis que os grupos apoiam), o patrono
(propõe reconhecimento e defesa a um terceiro). Quando a pressão passa o controle, denuncia. Se
denunciar antes, na fase 5 isso é guerra contra quem tem tropa em casa.

**Libertar e jogar com o libertado:** a cláusula `release_country` com grau escolhido (soberano ou
um feixe de súdito); o jogador troca de país para o novo (parte B). Libertar o próprio território
não precisa de acordo (comando da parte B); o acordo é o caminho quando a libertação vem com dívida,
base ou reconhecimento.

## 8. Como se chega a um acordo

### Proposta, contraproposta, aceitação

1. **Proposta:** um governo monta as duas colunas (o que dá, o que pede) e envia. A proposta é um
   comando (`GameCommand::Propose`), enfileirado e resolvido no dia, como os outros.
2. **Avaliação do outro lado:** a mesma função para IA e jogador (seção 10), com os termos à vista.
3. **Resposta:** aceitar, recusar com o termo que mais pesou, ou **contraproposta** (a IA tira a
   cláusula de maior custo para ela ou acrescenta a que fecha o saldo). No máximo três rodadas por
   proposta; depois, a mesma proposta só volta em 6 meses (escolha de desenho, contra a repetição).
4. **Assinatura** pelos governos e **ratificação** por dentro (abaixo). Vigora quando todos
   ratificam.

### Saldo de cada lado, em conta aberta

Cada cláusula vale, para cada parte, uma soma de termos com nome:

| Termo | Medida | Unidade |
|---|---|---|
| Dinheiro | valor presente dos fluxos (dívida, tributo, pagamento, renda de base) à taxa mundial | unidades de referência |
| Comércio | variação da receita de tarifa e do excedente do comércio no ano, vezes anos do prazo | unidades de referência |
| Território | valor adicionado e população dos estados que mudam | unidades de referência + gente |
| Segurança | força de quem promete defender sobre a ameaça medida, e vice-versa | pontos (fase 5; zero antes) |
| Soberania | cláusulas que o lado cede (política externa, intervenção, base estrangeira) | pontos por cláusula, de `clauses.ron` |
| Política interna | oposição dos grupos de interesse ponderada pelo peso (abaixo) | legitimidade |
| Confiança | reputação de quem promete: desconta o que é entregue no futuro | multiplicador |

- O que não é dinheiro vira dinheiro por **pesos declarados** em `rules.ron` (quanto vale um
  ponto de soberania em PIB do país), à vista na tela. Não há rótulo de "atitude": a IA aceita
  porque a conta fecha, e mostra a conta.
- **Sem sorteio.** A mesma proposta, no mesmo mundo, tem a mesma resposta.

### Quem aprova dentro do país

A ratificação usa a máquina da política (`politics.pt-BR.md`), não uma regra nova:

- Cada cláusula declara, em `clauses.ron`, **pesos por efeito** sobre o que os grupos de interesse
  já medem (tarifa, renda da terra, imposto, serviço militar) e dois efeitos novos: `sovereignty`
  (ceder política externa, base estrangeira, território) e `burden` (dívida e tributo sobre a
  receita). A postura de cada grupo sobre o acordo é a soma, efeito por efeito, como a postura
  sobre uma lei (`Politics::score`); a tela mostra os termos ("os grandes proprietários são contra
  porque a tarifa do trigo cai").
- **Apoio** = soma de peso × postura dos grupos, a mesma conta do "apoio dos grupos" das leis.
- **Quem precisa aprovar** depende da forma de governo, lida das leis em vigor: com parlamento e
  sufrágio, o apoio tem de passar de um limiar (o Senado de 1919); no regime de partido único, só
  pesam os grupos com força política fora do voto (o peso por renda e as forças armadas); a
  monarquia absoluta ratifica sozinha.
- **Custo de assinar contra a vontade:** quando o apoio fica abaixo do limiar e o governo
  ratifica mesmo assim (decisão 5), a legitimidade cai em proporção à oposição, e os movimentos
  medem o acordo: `revisionism` ganha causa com território perdido e reparação sobre a receita
  (os indicadores que `history-rails.pt-BR.md` já pede).

## 9. Quando se quebra

- **Quebra é o teste mensal falhar** (pagamento não feito, tarifa acima do teto, frota acima do
  limite, tropa na zona desmilitarizada, acordo assinado sem o suserano). **Denúncia** é sair pelo
  prazo e aviso do próprio acordo: não é quebra.
- **O que a quebra faz, sempre medido:**
  1. **Registro** no acordo (data, cláusula, quanto).
  2. **Suspensão recíproca:** o lado prejudicado pode suspender as cláusulas que dava em troca (a
     regra geral do direito dos tratados, Convenção de Viena de 1969, art. 60), sem quebrar.
  3. **Causa:** o lado prejudicado ganha uma causa contra quem quebrou, com tamanho medido (o valor
     da cláusula quebrada). É o que a escada de crise da fase 5 lê como casus belli.
  4. **Reputação:** um número por país, como o `default_history` da dívida, que sobe com cada
     quebra pelo valor dela e cai 10 % ao ano. A reputação desconta o valor que os outros dão às
     promessas futuras daquele país (seção 8, termo "confiança"). Quem quebra paga na próxima mesa.
- **Mudança de equilíbrio não é quebra automática.** A IA quebra quando o valor de quebrar passa o
  custo medido (causa dada ao outro, reputação, suspensão recíproca); a tela da IA mostra essa
  conta ao jogador que é a vítima, para a quebra não surpreender sem causa visível.

## 10. Como a IA avalia

- **A mesma função** para todos: `evaluate(world, proposal, party) -> Valuation`, com a lista de
  termos (seção 8). O jogador vê, na mesa, a `Valuation` do outro lado: é por isso que a IA aceita
  ou recusa.
- **Aceita** quando o saldo é positivo **e** a ratificação passa. **Contrapropõe** pela cláusula
  de pior termo. **Mantém** um acordo em vigor enquanto o valor de manter for maior que o de
  quebrar (seção 9).
- **Propostas da IA na fase 4**, poucas e com causa medida (a IA estratégica é da fase 6):
  - devedor em aperto (serviço perto do limite de calote) pede revisão ao credor; o credor aceita
    quando o valor da revisão passa o valor esperado do calote: **a moratória Hoover sai da conta**;
  - súdito com pressão de saída acima do controle pede cláusulas de volta, e denuncia se recusado;
  - país novo pede reconhecimento aos vizinhos e às potências, oferecendo o que a conta pede.
- **Custo de CPU:** avaliação só quando há proposta ou no teste mensal; sem acordos novos, o custo
  é o teste mensal das cláusulas contínuas (algumas centenas) e o serviço semanal do livro.

## 11. Paz, independência e reconhecimento são acordos

| Caso | Cláusulas | Observação |
|---|---|---|
| Paz com reparação (o caso de 1919) | `cede_states`, `release_country`, `debt` (moeda de referência, calendário), `arms_limit`, `demilitarized`, `occupation` (até condição de pagamento) | a fase 5 põe a proposta na mesa pelas exigências da crise |
| Revisão da reparação (1924, 1929, 1931, 1932) | `revise_debt`, às vezes com `debt` novo (o empréstimo Dawes) e fim de `occupation` | acordo entre devedor e credores |
| Independência com dívida (Haiti 1825, Indonésia 1949) | `release_country` ou `recognition`, `debt` ou `assume_debt` | dívida ao antigo dono ou herança do empréstimo colonial |
| Independência com laços (Filipinas 1946, Evian 1962) | `release_country`, `base`, `tariff_preference`, `currency_peg`, `capital_protection` | soberano com cláusulas residuais |
| Reconhecimento | `recognition` (com `border` quando divide pretensão), às vezes com `debt` ou `payment` | Hallstein, Tratado Básico |
| Sujeição | um feixe da seção 7 | |
| Compra de território | `cede_states`, `payment` | Alasca, Ilhas Virgens |

## 12. Dados de 1925 no formato novo

`data/scenario/1925/diplomacy.ron` continua com organizações, regimes e tarifas. Os 58 tratados
viram acordos com cláusulas, um a um, com a mesma fonte por linha:

| Tipo de hoje | Vira |
|---|---|
| `DefensiveAlliance` | `defence` mútua (dormente até a fase 5) |
| `Friendship` | `non_aggression` e/ou `recognition`, conforme o texto |
| `Consultation` | `consultation` |
| `ArmsLimitation` | `arms_limit` com os tetos do tratado (Washington: tonelagem e razão) |
| `Guarantee` | `border_guarantee` |
| `Peace` | as cláusulas contínuas que ainda valem em 1925 (`arms_limit`, `demilitarized`) |
| `Reparations` | `debt` no livro, com o calendário Dawes (decisão 6) |
| `DebtSettlement` | `debt` no livro (Reino Unido aos Estados Unidos, 1923) |
| `Occupation` | `occupation` até a data ou condição |
| `Protection` | feixe "protegido" |
| `Subjection` | o feixe do grau de `countries.ron` |
| `CustomsUnion` | `customs_union` |

O teste atual (`tests/diplomacy_1925.rs`) continua valendo e ganha: todo súdito de
`countries.ron` tem um acordo de sujeição; toda dívida do livro tem credor vivo; a soma do livro
fecha.

### Feito no contrato (etapa 2, primeira parte)

- `crates/bf-sim/src/treaty.rs`: `Clause`, `ClauseKind` (30 cláusulas), `ClauseCatalogue`,
  `Proposal`, `evaluate` (dinheiro em valor presente, soberania e confiança já com preço; os outros
  termos aparecem com a frente de cada um), `Ledger` e `InterstateDebt` (serviço semanal, teto de
  transferência, moratória, corte no calote, anexação), `validate_treaties`, `ledger_1925`.
- `data/diplomacy/clauses.ron`: catálogo, feixes de súdito, chaves do dono (`policy`) e pesos.
- `data/scenario/1925/diplomacy.ron`: os 58 tratados com `clauses` (ou `bundle`, os 7 de
  sujeição). O `kind` antigo fica como rótulo histórico, e o teste exige que cada tipo tenha a
  cláusula que o define.
- `data/scenario/1925/war_debts.ron`: reparação alemã (títulos A e B, 50 bilhões de marcos-ouro,
  parte nominal de 82 bilhões, anuidades Dawes, repartidas pelas porcentagens de
  Spa: França 52 %, Reino Unido 22 %, Itália 10 %, Bélgica 8 %; os 8 % dos outros aliados ficam
  fora, sem repartição na fonte) e dívida britânica aos Estados Unidos (US$ 4,6 bilhões, 1922 a
  1984, 3 % até 1932). Juro zero e 50 anos na reparação são escolha de desenho, marcada.
- `assets/i18n/{pt-BR,en}/treaties.ftl`: nome e efeito de cada cláusula, e para cada frente o
  texto "sem efeito até…": toda cláusula dormente diz na tela por que dorme e o que a acorda
  (teste `every_text_exists_in_both_languages`).
- Pendente de fonte lida (fica sem número, anotado na cláusula): tetos de exército de
  Saint-Germain, Trianon e Neuilly; a taxa de 3,5 % britânica a partir
  de 1932; a renda anual do canal do Panamá.

### Feito no tick (etapa 2, segunda parte): o livro de dívidas

- **Onde:** `Economy::ledger`, servido no fim de `econ::money::week` (`treaty_service`), depois do
  mercado de títulos. No hash só quando não está vazio: com a chave `war_debts_1925` desligada, o
  hash de 10 anos é o da `main`.
- **Unidade:** a da economia, dólares de 2011 a preço-base de 1925. As dívidas de 1925 entram pelo
  ouro (marco-ouro e dólar de 1925) e pelo fator 12,85 do CPI-U que `economy.pt-BR.md` já usa.
- **Serviço:** juro e anuidade da semana, do Tesouro do devedor ao do credor; pesa mais com a
  moeda fraca (câmbio real, como `debt_fx_local`), e o credor recebe o que saiu do devedor. Entra
  em `Budget::interest` e o estoque em `Budget::debt` do devedor.
- **Prêmio e calote:** a dívida do livro conta no prêmio de risco como dívida externa em moeda
  estrangeira e o serviço conta no limite de calote e na reestruturação. No calote, o livro perde a
  mesma fração que a dívida de mercado (metade, ou 40 % na reestruturação), e cada credor perde o
  seu crédito.
- **1925–1935, chave ligada:** a Alemanha começa devendo 39 % do PIB aos credores (França 52 %,
  Reino Unido 22 %, Itália 10 %, Bélgica 8 % da reparação) e chega a 25 % em 1935, sem calote; o
  título alemão paga 6,7 % contra 5,1 % do britânico em 1926. O Reino Unido deve 13 % do PIB aos
  Estados Unidos e tem 7 % de créditos.
- **Save:** o snapshot é postcard, que não aceita campo novo; save da `main` não carrega neste
  binário (vale para todo campo novo desde a demografia). O cliente ainda não grava o mundo; o que
  se confere é salvar e recarregar no mesmo binário com o mesmo hash. Proposta ao orquestrador:
  versão de formato com migração antes de o cliente gravar mundos.

### Feito: a ponte entre cláusula e operação de fronteira

- `treaty_exec::settle(catálogo, proposta, chave)` traduz as cláusulas de um tratado assinado;
  `treaty_exec::queue(mundo, acerto, ano)` põe em movimento. Quem assina chama os dois: a
  negociação dos tratados e a paz da guerra (fatia D).
- **Território** vira operação de fronteira, na fila do sistema `borders` (fim do dia, cada uma
  conferida antes de mexer em algo), na ordem do tratado: cessão → `Transfer`; país novo →
  `Secede`, independente ou súdito do lado que recebe quando a cláusula nomeia um feixe, com
  todas as partes como signatárias; união → `Annex`. Cessão e união pedem um dador e um
  recebedor; mais que isso é recusado na tradução.
- **Dívida do acordo** vai para o livro por um termo novo das operações,
  `DebtTerm::Agreement { debtor, creditor, treaty, terms }`, numa `Operation::Terms` depois do
  território: o país que nasce pelo mesmo tratado já pode dever ou receber (a independência que
  nasce devendo). Os nomes se resolvem quando a operação roda; nome desconhecido não cria linha
  de um lado só.
- **Pagamento** move Tesouros na hora; **revisão** muda as linhas do credor naquele tratado
  (juro, anuidade, prazo, carência; perdoa, nunca acrescenta).
- O resto fica guardado para valer enquanto o acordo vigora.
- A frente `Borders` passa a viva: cessão, país novo e união deixam de aparecer dormentes.
- Testes (`tests/treaties_bridge.rs`), cada um conferindo as somas das fronteiras, o saldo do livro
  e o dinheiro: paz com cessão de estado e reparação; independência da Nigéria devendo ao Reino
  Unido e como protetorado dele; união da Áustria à Alemanha com pagamento e perdão da parte
  francesa da reparação com carência; recusa de cessão com dois recebedores.
### Feito: reconhecimento

- `GameWorld::treaties.recognition` (`treaty::Recognition`): só os pares que não se reconhecem.
  No hash só quando não está vazio.
- `data/scenario/1925/recognition.ron`: a lista curta de 1925, cada linha com fonte lida: os
  Estados Unidos não reconhecem a URSS (até 1933, referência); a Mongólia só é reconhecida pela
  URSS; o Tibete, por ninguém. A lista cresce com fonte, não com memória. A Convenção de Simla
  passa a ser o Tibete aceitando a fronteira, sem o Reino Unido reconhecê-lo como Estado.
- `recognition_conflicts`: numa proposta, toda cláusula contínua que não seja o próprio
  reconhecimento exige que dador e recebedor se reconheçam; pagamento, cessão e dívida podem.
  `validate_recognition` confere isso nos tratados em vigor em 1925.
- País novo: `Recognition::on_new_country` (só quem assinou a criação reconhece); anexação:
  `on_annex`. A parte B das fronteiras chama as duas na operação.
- "Não reconhecido" é derivado: `recognised_by_share` (parcela do PIB mundial que reconhece).

### Feito: o registro de cada linha e o dos acordos

- **Entra desligado** (regra do dono de 2026-11-17: regra nova entra desligada, com o hash de 101
  anos igual ao da `main`): `ledger_record` em `data/rules.ron` (`game::Switches`), `false`; ligue
  com `BF_RULES=ledger_record` ou `bf-bench --rule ledger_record`.
  Desligado, a linha que acaba sai do livro como antes, nada é registrado, e os campos novos não
  entram no hash da linha. Ligar é um PR pequeno à parte, julgado pelos agregados. Os acordos
  gravados por `queue` não dependem da chave: no jogo de hoje ninguém assina, e o hash só muda
  quando há acordo.

- **O que a linha guarda:** `paid` (serviço pago desde que a linha foi escrita, em unidades de
  referência, juro e principal juntos; para as linhas de 1925, desde a data de início, porque o
  pago antes de 1925 não está nos dados) e `written_off` (o que foi cortado: calote, perdão por
  revisão, repúdio, e o principal que sobra quando o calendário acaba).
- **Estado da obrigação** (`Obligation`): `Open`, `Closed { ano }` (paga, ou prazo esgotado sem
  atraso) e `Repudiated { ano }`. Só a linha aberta deve, é servida, entra nas somas (`owed_by`,
  `claims_of`, serviço anual, prêmio, influência) e pode ser cortada. A linha encerrada passa
  para `Ledger::closed`, o registro, em vez de ser apagada; fica fora de `debts`, que o serviço
  semanal percorre, para o custo não crescer com o tempo de jogo (regra 7 de
  `performance.pt-BR.md`). Atraso e moratória não são estados guardados: a
  tela os lê dos campos da linha aberta, para não haver duas fontes.
- **Repúdio:** `Ledger::repudiate(id, devedor, ano)` corta a linha inteira de uma vez, dos dois
  lados, e devolve o credor e a perda (a causa da seção 9, que a quebra vai usar). O livro continua
  somando zero.
- **Acordos assinados:** `GameWorld::treaties.agreements`. `treaty_exec::queue` grava cada acordo
  com as partes, o ano, o prazo, o aviso e as cláusulas contínuas (`kept`, que antes se perdiam),
  e devolve o id. `TreatyState::expire(ano)` encerra o acordo de prazo fixo no aniversário e o
  passa para `TreatyState::ended`, longe dos acordos em vigor que o teste mensal vai ler; ainda
  não há renovação tácita nem denúncia. No hash só quando há acordo: sem acordo, o hash é o do
  reconhecimento sozinho.
- **Save:** versão 16 (`saves.pt-BR.md`).
- **Falta:** chamar `expire` no tick (junto do teste mensal de cumprimento, que é a próxima
  fatia), os tratados de 1925 como acordos em vigor no início, e a quebra lendo o repúdio.

### Feito: os acordos em vigor e o registro de quebras (desligados)

- **Os tratados de 1925 como acordos**, atrás de `treaties_in_force` em `data/rules.ron`
  (`false`): `TreatyState::seed_1925` copia os tratados de `diplomacy.ron` em vigor na data de
  início que têm cláusulas, só com as cláusulas contínuas (as de execução única agiram antes de
  1925). O lado forte (`senior`) é o lado A; no tratado sem lado forte, todos são o lado A. Sem
  prazo: o fim escrito no arquivo é história, não roteiro (com `treaty_terms`, vale o prazo já
  previsto em 1925; "O prazo previsto"). Desligada, só ficam os acordos
  assinados em jogo (independência, paz), e o hash é o da `main`.
- **O que a guerra pede a terceiros:** `TreatyState::duties(agressor, atacado)` lê os acordos em
  vigor e devolve, na ordem dos acordos e das cláusulas, quem entra ao lado do atacado (`defence`,
  `border_guarantee`), quem entra ao lado do agressor (`offence`, com as partes nomeadas), quem
  fica fora (`neutrality`) e se o próprio agressor quebra uma `non_aggression`. Casos de teste: a
  Itália de 1914 (a Tríplice era defensiva e a Áustria-Hungria declarou primeiro: ninguém é
  chamado) e o Pacto de Aço de 1939 (ofensiva e defesa: a Itália é chamada em qualquer guerra
  alemã).
- **Duas cláusulas novas**, com as definições do ATOP v5.1 (Leeds, Ritter, Mitchell e Long, 2002)
  e da COW Formal Alliances v4.1 (Gibler, 2009): `offence { against }` (entrar na guerra que o
  parceiro começa) e `neutrality` (não ajudar quem está em guerra com o parceiro; tipo IIa da COW,
  que `influence::cow_type` passa a produzir).
- **Registro (9.1) e causa (9.3):** `TreatyState::record_breach(acordo, cláusula, por, valor, data,
  causa)` só grava quando o acordo está em vigor, a cláusula existe e quem quebra dá a cláusula;
  cada parte a quem a cláusula era devida ganha uma causa contra quem quebrou, com o valor
  dividido entre elas. `BreachCause`: `CallUnanswered { war }`, `Attacked { war }`,
  `ServiceUnpaid`, `TestFailed`, `Repudiated`. `TreatyState::cause(quem, contra)` soma as causas:
  é o que a crise lê como casus belli.
- **Suspensão recíproca (9.2):** `TreatyState::suspended(acordo, cláusula, por)` é verdadeira
  quando outra parte quebrou antes uma cláusula do mesmo acordo devida a `por` (a Itália de 1939,
  depois da quebra alemã da consulta). ESCOLHA DE DESENHO: a suspensão é automática; escolhê-la é
  da mesa de negociação.
- **Fora desta fatia:** a reputação (9.4), que espera as decisões P1–P3 do dono; o teste mensal de
  cada cláusula contínua e a chamada de `expire` no tick.
- **Quem chama por nome:** a quebra e a causa guardam a sigla do país, não o índice: `by` é a
  sigla (a guerra passa `world.countries` → sigla).
- **Save:** versão 22 (`saves.pt-BR.md`).

### Feito: o passo mensal dos acordos (desligado)

- **Onde:** `treaty_system::TreatyMonth`, no dia 2 de cada mês, atrás de `clause_tests` em
  `data/rules.ron` (`false`). Desligado, o sistema não entra no agendador, e o hash é o da `main`.
- **Prazo:** em janeiro, `TreatyState::expire` encerra os acordos de prazo fixo vencido e os passa
  para `ended`.
- **Tributo** (`tribute`): quem dá paga, todo mês, um doze avos do valor anual a cada parte que
  recebe, de Tesouro para Tesouro. A soma dos Tesouros não muda. O Tesouro que não tem o valor do
  mês não paga, e isso é quebra (`ServiceUnpaid`), no máximo uma por ano por cláusula e por quem
  dá. A quebra dá ao recebedor uma causa do valor do mês.
- **As outras cláusulas contínuas** esperam o que medir (seção 14):
  - `capital_protection`: quem perdeu as fábricas na expropriação;
  - `demilitarized` e `arms_limit`: onde estão as forças e quantas são;
  - `tariff_cap` e as outras tarifas: a tarifa no comércio.

  Até lá, o teste delas não grava quebra.
- **Custo:** um mês percorre os acordos em vigor e as cláusulas de tributo. Sem acordos, o sistema
  volta na primeira linha.

### Feito: a reputação (9.4), desligada

- **Decisões do dono de 2026-11-18**, as três como recomendado:
  - **P1:** duas reputações, `security` e `general` ([`treaty::is_security`]);
  - **P2:** a chamada sem resposta no prazo conta como honrar (regra da guerra);
  - **P3:** a troca de regime corta a de segurança pela metade.
- **Onde:** `TreatyState::reputation`, por sigla, em unidades de referência. Atrás de `reputation`
  em `data/rules.ron` (`false`), guardada em `reputation_on` quando o mundo é criado. Desligada,
  a quebra grava e dá causa, mas não pesa em reputação, e o hash é o de antes.
- **Sobe:** `record_breach` soma o valor da quebra à reputação da espécie da cláusula.
- **Esquece:** um décimo por ano (`Weights::reputation_decay`), em janeiro.
- **Troca de regime:** o passo mensal (`treaty_system`) lê as mudanças de lei do grupo da forma
  de governo desde a última passagem, e corta pela metade a reputação de segurança de cada país
  que mudou.
- **Na mesa:** `evaluate` desconta a promessa de cada cláusula pela reputação da sua espécie, sobre
  o PIB de quem promete (`EvalInputs::reputation`).
- **Save:** versão 24.

### Feito: a mesa de negociação na simulação (desligada)

- **Onde:** `treaty_table`, `TreatyState::table`, atrás de `negotiation` em `data/rules.ron`
  (`false`). Desligada, o passo semanal não roda e as propostas ficam na mesa sem resposta.
- **Comandos:**
  - `ProposeTreaty { tag, to, proposal }`, com `tag` no lado A;
  - `AnswerProposal { tag, id, answer: Accept | Refuse | Counter(proposta) }`;
  - `Denounce { tag, agreement }`.
- **Passo semanal** (`TableWeek`, às segundas):
  - aplica as respostas dos jogadores;
  - a IA responde ao que lhe foi dirigido na primeira semana (`respond`);
  - vence o prazo de 4 semanas das propostas ao jogador;
  - faz as denúncias;
  - esquece as propostas fechadas há mais de 6 meses.
- **A resposta da IA** é a conta de `evaluate`, pela mesma leitura que a tela usa
  (`treaty_table::account`). Ela aceita o saldo positivo. Senão, contrapropõe:
  1. baixa o valor da cláusula de pior saldo para ela (pagamento, tributo, principal da dívida) até
     o saldo fechar, ou tira a cláusula;
  2. faz no máximo 3 mudanças, até a terceira rodada;
  3. se não fecha, recusa com o termo que mais pesou.
- **Contraproposta:** volta com os lados trocados (quem respondeu passa a propor).
- **Aceita:** vira acordo pela ponte (`treaty_exec::settle` e `queue`).
- **Proposta recusada ou vencida:** fica bloqueada por 6 meses; a mesma proposta não volta antes.
- **Denúncia:**
  - com aviso, o acordo acaba no fim do aviso (`term_years`), sem quebra;
  - sem aviso, acaba na hora e é quebra (`BreachCause::Denounced`) de cada cláusula que quem
    denuncia dá. O valor de cada quebra é zero até a mesa dar preço à cláusula para o prejudicado.
- **Ainda não:**
  - a ratificação dentro do país (seção 8), que passa sempre;
  - os limites de cada parâmetro no catálogo;
  - `proposal_view` com quem é contra e a ratificação, para a tela;
  - a chamada de defesa já está na guerra (`AnswerCall`, #184).
- **Save:** versão 25.

### A terra na mesa (RV3, passo 1, chave `land_not_for_sale`, desligada)

Decisão do dono em 2026-12-23: a terra ganha preço em dois passos. Este é o primeiro, a trava; o
segundo dá preço, em anos do produto do estado, a colônia e território distante.

- **O problema:** a conta (`treaty::evaluate`) dá valor zero à terra cedida e à fronteira reconhecida.
  A IA aceita todo saldo positivo, então vende um estado ou uma reivindicação por qualquer pagamento.
- **A regra** (`treaty_table::locked`): em paz com quem recebe, a IA recusa o tratado em que ela
  - cede estados, liberta um país dos seus estados ou entra em união com outro;
  - reconhece a fronteira de um país contra o qual tem reivindicação em `claims.ron`. Conta a
    reivindicação que ainda não começou; a que já acabou não conta.
- **O pagamento não importa,** e a IA não faz contraproposta: recusa pelo termo "Território", que a
  mesa mostra como resposta provável antes de enviar.
- **Em guerra com quem recebe,** a trava não age: a paz pode tomar terra, como antes. Com um terceiro,
  ela continua a valer.
- **O que não muda:** o jogador cede o que quiser; a IA pode receber terra; a crise e a independência
  têm regras próprias e não passam por aqui.
- **Limite:** só trava as reivindicações de `claims.ron`. Os motivos "terra perdida" e "minoria"
  (`ai.pt-BR.md`, GV1) ainda podem ser renunciados por dinheiro.
- **Custo até o passo 2:** compras de terra em paz, como a das Ilhas Virgens (1917), ficam impossíveis
  contra a IA.

### À vista até onde o caixa vai (PG1, chave `payment_within_cash`, desligada)

Decisão do dono em 2026-12-23: PG1 = B e PG1a.

- **O problema:** `treaty_exec::queue` tira o valor inteiro do Tesouro na assinatura. Antes dela a
  mesa só confere o teto do catálogo (`limit_violations`). Um país sem caixa assina assim mesmo, e a
  conta vira títulos, cortes de compras e calote.
- **A regra** (`treaty_table::at_sight`, `unpaid`): o que um país paga à vista num tratado vai até o
  **caixa** do Tesouro (zero se estiver no vermelho) mais o **crédito**, um ano do déficit que a regra
  do orçamento admite: `5 % do PIB × (1 − dívida / 150 % do PIB)`. Os dois números são os de
  `econ::money` (`DEFICIT_TARGET`, `DEBT_LIMIT`); nenhum valor novo.
- **Conta-se o tratado inteiro:** a soma das cláusulas de pagamento de quem paga, repartida entre
  pagadores e recebedores como `treaty_exec::settle` reparte.
- **A IA que paga** oferece o que consegue pagar, se o resto do tratado ainda lhe servir; senão recusa
  pelo termo "Dinheiro".
- **Se o caixa sumiu depois do envio,** a assinatura falha e nada se move.
- **Em guerra** (PG1a), o que se paga a um inimigo não conta.
- **Fora da regra, de propósito:** o freio dos juros e o teto de déficit fixado pelo governo, que a
  regra do orçamento também lê. A decisão só fala da dívida.
- **A exigência aceita numa crise** não passa pela mesa e tem regra própria, logo abaixo (PG1b).
- **Para a tela:** `at_sight` dá caixa e crédito separados; `unpaid` dá quem não consegue pagar e quanto
  falta. A mesa (`treaty_view::weigh`) mostra em cada cláusula de pagamento até onde cada pagador vai,
  avisa quando passa, segura o envio e oferece "Passar o que falta para dívida" (a dívida nasce com os
  termos iniciais do editor). A proposta recebida que não dá para pagar à vista não se aceita como está.

### Exigência de crise: à vista até o limite, o resto em dívida (PG1b, chave `demand_rest_as_debt`, desligada)

Decisão do dono em 2026-12-23: PG1b = A.

- **O problema:** a exigência aceita numa crise vai direto a `treaty_exec::settle`, sem a mesa. O valor
  inteiro sai do Tesouro na hora, e recusar por falta de caixa não serve: quem cede já escolheu pagar.
- **A regra** (`treaty_table::rest_as_debt`): cada pagamento sai à vista até o limite da PG1
  (`at_sight`: caixa mais um ano do déficit admitido). O que falta vira dívida com quem exigiu: **20
  anos, parcela igual, 5 % ao ano**, em valor de referência, sem carência. Prazo e juro são escolha do
  dono.
- **Duas exigências aceitas na mesma semana** dividem o mesmo limite.
- **Entre países em guerra** o pagamento continua inteiro, como na PG1a.
- **Chave própria:** vale com ou sem `payment_within_cash`.
- **O que não mudou:** a IA decide se cede pelo valor exigido, à vista ou não. O juro da dívida não entra
  nessa conta.
- **Para a tela:** o acordo da crise leva a dívida como qualquer outro; quem exige ainda não vê, antes de
  exigir, quanto receberia à vista.

### O preço da terra (RV3, passo 2, chave `land_price`, desligada, junto com `land_not_for_sale`)

Decisões RV3a e RV3b do dono em 2026-12-23. Dados em `data/diplomacy/land_sales.ron`.

- **O que está à venda:** as colônias, mais o Alasca e o Havaí, que eram territórios e não estados da
  União. Ficam fora:
  - os 18 estados que são mandato da Liga das Nações. É regra nossa, apoiada no artigo 22 do Pacto e no
    artigo 5 do mandato da Palestina; não lemos cláusula igual para cada um dos outros;
  - Kwantung, Weihaiwei e Guangzhouwan, arrendados da China;
  - Argel, Orã e Constantina, departamentos da França. O sul da Argélia está à venda.
- **O preço** (`treaty_table::land_worth`): 20 anos do valor que as fábricas, minas e fazendas do estado
  adicionam, a preço de base. Os 20 anos são um **valor de desenho**: a perpetuidade aos 5 % com que a
  mesa desconta promessas. Não há fonte para o tamanho.
- **A conta:** quem cede perde o preço e quem recebe ganha o mesmo, no termo "Território". A IA vende
  acima do preço e compra abaixo dele.
- **A contraproposta:** a IA que vende por menos pede o que falta para o preço, com a terra ainda no
  tratado. A IA que compra por mais oferece o preço.
- **Em guerra entre as partes,** nada disso conta: a paz toma terra como antes.
- **Só liga depois do limite do pagamento à vista** (PG1): sem ele, a compra é paga com dinheiro que o
  Tesouro não tem.
- **Sem produto, não está à venda.** O preço de uma terra que não produz nada daria zero, e ela sairia
  de graça. Na partida de 1925 são 23 dos estados da lista, sem habitante no jogo,
  quase todos ilhas, alguns de valor estratégico: Bermudas, Gibraltar, Guam, Santa Helena, Maldivas,
  Seicheles, Polinésia Francesa, Wallis e Futuna, Terras Austrais Francesas, Clipperton, Ilhas do Mar de Coral, Ashmore e Cartier, Norfolk,
  Heard e McDonald, Cook, Niue, Pitcairn, Gilbert e Ellice, Bouvet, Ilhas Christmas e Cocos,
  Chagos, Spratly e Ilhas Menores dos Estados Unidos.

### A IA que propõe compra e venda (RV3c, mesma chave, com `negotiation`)

Módulo `land_offers`. O dono pediu em 2026-12-23 que a IA também proponha, principalmente nos casos
históricos. A proposta chega à mesa como qualquer outra, com 4 semanas de prazo.

- **Os casos históricos** (`cases` de `land_sales.ron`). A IA do comprador propõe uma vez, no mês do
  caso, ao preço da terra. Vale se os dois países existem, estão em paz entre si e o vendedor ainda tem
  a terra. O caso dá a proposta, não a resposta. Na história, nenhuma das três ofertas foi aceita:

  | Mês | Comprador | Vendedor | Terra | Pagamento | Fonte |
  |---|---|---|---|---|---|
  | out. 1929 | Estados Unidos | Reino Unido | Honduras Britânica e Trinidad (Bermudas não têm produto) | abatimento da dívida de guerra | Hoover, *Memoirs*, v. 2, p. 345-346 |
  | set. 1936 | Guatemala | Reino Unido | Honduras Britânica | à vista | FRUS 1937, v. V, doc. 143 |
  | dez. 1946 | Estados Unidos | Dinamarca | Groenlândia | à vista | FRUS 1947, v. III, doc. 414, nota |

  O mês de 1936 é o da nota que conta a oferta como já recusada. A compra das Falklands, de 1953, fica
  fora até haver fonte com página.
- **Fora dos casos,** em janeiro, na vez de cada país:
  - quem está em atraso com outro governo oferece terra ao maior credor: a mais barata que cobre o
    atraso, ou a mais cara que tem;
  - senão, quem tem reivindicação aberta (`claims.ron`) sobre terra à venda propõe comprá-la.
- **Os freios são valores de desenho.** Um país tem a sua vez a cada 5 anos, e a mesma terra volta no
  máximo a cada 10. O jogador recebe no máximo uma oferta de terra por ano; o caso histórico passa na
  frente. Os freios saem do calendário, e o save não ganha campo.
- **Só terra própria.** A IA nunca oferece terra de aliado ou de súdito.
- **Só com quem pode pagar.** Com `payment_within_cash`, a IA não propõe uma venda à vista maior que o
  caixa e o crédito de quem compra. Medido no mundo de 1925: com esse limite, a proposta de 1936 não
  aparece, porque Honduras Britânica custa cerca de metade do PIB anual da Guatemala. A de 1946 aparece,
  e a de 1929 também, porque é paga com abatimento de dívida. O pagamento financiado (PG1b) pode trazer
  a de 1936 de volta.
- **Entre duas IAs** (RV3d, decisão do dono em 2026-12-23; `land_offers::ai_sells_to_ai`): o preço
  cheio não basta, e o vendedor só vende se está em atraso com outro governo. Com o jogador, o preço
  basta.

### Feito: os limites de cada parâmetro

- **Onde:** `limits` de cada cláusula em `clauses.ron`, com parâmetro, unidade (`ShareOfGdp`,
  `ShareOfGdpYearly`, `Fraction`, `Years`), mínimo, máximo e passo. Todos são escolhas de desenho
  anotadas:
  - pagamento até 2 PIBs anuais de quem dá;
  - tributo até 20 % do PIB por ano;
  - principal da dívida até 3 PIBs, juro de 0 a 15 %, prazo de 1 a 99 anos;
  - frações (parte adiável, parcela assumida, teto e margem de tarifa) de 0 a 1.
- **Base do PIB:** a parte em PIB é do lado que dá, somado entre os seus membros, no ano da
  proposta.
- **Leitura:** `treaty::params(kind)` dá os parâmetros numéricos de uma cláusula, e
  `treaty::limit_violations(cat, proposta, pib)` dá os que estão fora do limite. O editor da tela usa
  as mesmas duas funções.
- **Na mesa:** a proposta fora do limite fecha como `Failed`, com o motivo, e não é cumprida.

### Feito: as uniões aduaneiras e as tarifas dos acordos, para o comércio

- `TreatyState::customs_unions(siglas, data)`: os pares ligados por uma união aduaneira de acordo
  em vigor na data, nos dois sentidos, em ordem e sem repetir. Uma união de várias partes entra
  com todos os pares entre os membros. Só conta a cláusula com o `until` ainda não passado. Uma
  quebra entre dois membros tira só o par deles (9.2 por par); os outros membros mantêm a união.
- `TreatyState::customs_union_seniors(siglas, data)`: quem lidera cada união, `(membro, sênior)`
  (a Suíça para Liechtenstein, a França para Mônaco e o Sarre).
- `TreatyState::tariff_relations(siglas, data)`: as relações de tarifa dos acordos em vigor
  (união nos dois sentidos, preferência e teto de quem dá para quem recebe), na forma de
  `TariffRelation` do comércio. A tarifa congelada (`TariffCap { rate: None }`) trata todos os
  parceiros igualmente e não entra.
- **Fonte única** (decisão do orquestrador): o comércio troca `diplomacy.ron` por esses leitores
  quando `treaties_in_force` estiver ligada. Com os dados de 1925, na data de início, a lista é
  idêntica à que o comércio lia do arquivo (teste
  `the_unions_of_1925_are_the_pairs_of_the_diplomacy_file`).
- **Dado de 1925:** a união do Sarre com a França ganhou o `until` na própria cláusula
  (1935-03-01, os quinze anos de Versalhes, art. 49), porque os acordos não copiam o fim do
  tratado.

### O prazo previsto

Atrás de `treaty_terms` (desligada; precisa de `treaties_in_force`). O acordo de 1925 acaba na data
que já estava marcada ou prometida em 1/1/1925 (`term_end` em `diplomacy.ron`), copiada para o
`until` de cada cláusula na criação do mundo. No dia 2 de cada mês, o acordo em que todas as
cláusulas já venceram vai para `ended`, sem quebra e sem perda de reputação. Vale também para o
acordo assinado em jogo. O fim que a história só decidiu depois (`until` do tratado) continua
sendo referência, não roteiro.

| Acordo | Fim previsto em 1/1/1925 | De onde vem | Fim na história |
|---|---|---|---|
| Ocupação da Nicarágua | 31/1/1925 (dia: estimativa) | nota dos EUA de 14/11/1923, citada em FRUS 1925, v. II, doc. 473 | 3/8/1925, prorrogada em 14/1/1925 |
| Ocupação do Ruhr | 16/8/1925 (contado da assinatura: estimativa) | Plano Dawes: tropas fora em um ano | 25/8/1925 |
| Ocupação da Renânia | 10/1/1935 | Versalhes, arts. 428 e 429: quinze anos | 30/6/1930, acertada na Haia em 1929 |
| União aduaneira do Sarre | 1/3/1935, já na cláusula | Versalhes, art. 49 | 1/3/1935 |

Ficam sem prazo, porque não se achou um fim previsto em 1925: Tratado de Darin (substituído em
1927), Cuba (1934), Panamá (1939) e Egito (1936). O Tratado Naval de Washington também fica: o texto
sobre a duração não foi lido. O tratado Anglo-Iraquiano é vínculo de `countries.ron`, sem cláusula,
e não vira acordo.

Um acordo em vigor aproxima as partes (`relations.rs`); quando ele acaba, a hostilidade entre elas
pode subir. Alemanha e potências da Renânia continuam ligadas por Versalhes; Nicarágua e EUA não têm
outro acordo no dado.

### Assinado antes de 1925

Atrás de `signed_treaties_enter` (desligada; precisa de `treaties_in_force`). O tratado de
`diplomacy.ron` assinado até 1/1/1925 e que ainda não valia vira acordo na sua data, no passo
mensal seguinte (dia 2). É um só: o das Nove Potências, assinado em 6/2/1922 e em vigor em
5/8/1925. Os assinados depois (Locarno, Berlim, Neutralidade Soviético-Turca) não entram: dependem
do rumo que o jogo tomou.

**A cláusula das Nove Potências foi corrigida no dado.** Estava como garantia de fronteira, que
chamaria sete potências à guerra se a oitava atacasse a China. O texto não promete isso: no art. I
as potências respeitam a soberania e a integridade da China, e o art. VII prevê comunicação
franca entre as potências interessadas. Agora são não agressão das oito à China e consulta, que o
jogo abre a todas as partes. A potência que atacar a China quebra
o tratado, e ninguém é chamado. A porta aberta continua como estava, sem efeito.

### Os degraus da anuidade

Atrás de `annuity_steps` (desligada). O tratado que já tinha marcado pagamentos diferentes para os
anos seguintes (`schedules` em `war_debts.ron`) muda a anuidade das suas linhas no passo mensal
depois da data (dia 2). No cenário é só o Plano Dawes, em bilhões de marcos-ouro, com o ano do
plano começando em 1º de setembro:

| A partir de | Anuidade |
|---|---:|
| 1/9/1924 | 1,00 |
| 1/9/1925 | 1,22 |
| 1/9/1926 | 1,20 |
| 1/9/1927 | 1,75 |
| 1/9/1928 | 2,50 |

Cada credor recebe a sua parte (Spa). A linha cuja anuidade um acordo mudou saiu do calendário e
não anda mais; uma moratória que deixa a anuidade como estava não a tira.

O que fica de fora:

- a variação de até 250 milhões no terceiro e no quarto ano e o suplemento do quinto pelo índice de
  prosperidade;
- quem paga: no plano, parte vem das ferrovias, da indústria e, no primeiro ano, do empréstimo
  externo; no jogo, tudo sai do Tesouro;
- as anuidades incluem os exércitos de ocupação e as comissões de controle. O jogo não os separa;
- com juro zero, a anuidade cheia quita os 50 bilhões bem antes dos 50 anos do prazo;
- a conta do credor na mesa só vê os degraus que faltam com `debt_worth_by_flow`; sem ela, até
  setembro de 1928, uma revisão lhe parece melhor do que é.

### Quanto vale a dívida

Atrás de `debt_worth_by_flow` (desligada). Na mesa, a revisão (`revise_debt`) vale a diferença entre
o que o livro pagaria com os termos novos e o que pagaria sem eles, trazida a hoje pela taxa da mesa
(5 % ao ano). A previsão (`debt_worth.rs`) segue as regras que o próprio jogo aplica:

- a linha paga a anuidade até acabar o principal ou o prazo, o que vier antes;
- contam as anuidades que o tratado já marcou (`annuity_steps`) e a pausa em vigor;
- **calote:** no ano em que o serviço em moeda estrangeira passa de 30 % da receita, metade de cada
  linha se perde, e de novo no ano seguinte se ainda passar. É um degrau, não uma chance: abaixo do
  limite, o credor espera receber tudo.

Desligada, a conta é a anuidade de hoje vezes os anos que faltam. O principal não entra, embora o
livro pare de cobrar quando ele acaba.

**O que decorre disso:** longe do limite, todo alívio é perda para o credor, e a IA recusa. Além do
limite, uma anuidade menor que evita o calote vale mais do que a dívida cheia.

O que a previsão não vê: crescimento, inflação, empréstimos novos, teto de transferência e os outros
dois calotes (Tesouro vazio e juro que passa de metade da receita). A receita fica como está hoje.

### A fazer: a paz entre coalizões na mesa

A paz da guerra terrestre (#206) já sai pela mesa (`a_peace_signed_at_the_table_ends_the_war`).
A guerra lê a proposta assinada entre os **líderes** dos dois lados, e a paz em separado de um
aliado fica para depois. Para uma paz com vários de cada lado (Versalhes, Saint-Germain, Paris
de 1947), a mesa precisa de cinco coisas:

1. **Quem responde:** hoje a proposta tem um só `to`, e só ele responde. Numa paz entre
   coalizões, cada país do outro lado responde, e a proposta só é assinada quando todos aceitam
   (o tratado de Versalhes foi assinado por cada aliado). Recusa ou contraproposta de um membro
   devolve a mesa ao proponente.
2. **A conta de cada membro:** `evaluate` já conta cada parte pelas linhas que lhe tocam, e a
   reparação dividida pelos pares (`settle` divide por `n`). Falta a mesa somar a resposta de
   todos.
3. **Cessão com vários lados:** a ponte recusa cessão ou união com mais de um dador ou recebedor.
   Numa paz de coalizão cada cessão precisa nomear o país (`Side::Parties([..])` com um só país
   de cada lado), e a tela tem de obrigar isso.
4. **A paz em separado:** um membro que assina sozinho com o inimigo sai da guerra. A guerra
   (`war::fight`) precisa ler a proposta assinada entre quaisquer membros dos dois lados, e não
   só entre os líderes, e tirar da guerra quem assinou. Se a coalizão tinha uma cláusula de não
   paz em separado (o Pacto de Londres de 1914), a paz em separado é quebra dela.
5. **A cláusula de não paz em separado:** a cláusula não existe no catálogo. Seria uma cláusula
   contínua, de segurança, entre aliados: quem assina sozinho a quebra.

Nada disso muda o hash enquanto `negotiation` e `war` estiverem desligadas. É uma fatia própria,
com a guerra.

### A paz entre coalizões (FN9, chave `coalition_peace`, desligada)

Decisão do dono em 2026-12-03 ("recomendadas"): o fim do custo da guerra entra em qualquer
proposta, e cada membro aceita a sua parte. Código em `war::support::coalition` e
`treaty_table::week_full`; valor em `data/military/war.ron`, `support.end_years` (VALOR DE
PROJETO). Precisa de `war` e `negotiation`.
- **A proposta das duas coalizões:**
  - O líder que perde propõe pelo seu lado inteiro: todo membro de cada lado da guerra vira
    parte.
  - Cada cláusula da exigência passa a nomear o líder que a dá ou recebe
    (`Side::Parties([líder])`), e a ponte segue recebendo cessões com um só país de cada lado
    (item 3 acima).
  - Um membro que nenhuma cláusula nomeia só ganha o fim da guerra.
  - Guerra com um país de cada lado: a proposta é a de antes.
- **Cada membro responde:** a proposta aceita pelo destinatário só é assinada quando todo
  membro do lado dele sem jogador aceita a sua parte pela própria conta. A recusa de um vale
  como recusa da proposta, com o termo que mais pesou para ele (item 1 e item 2 acima).
- **O fim da guerra na conta:**
  - Na proposta com um inimigo, a conta da IA soma o custo das suas forças por `end_years`
    milésimos de ano (1.000: um ano), a preço da semana (`war::third::forces_cost_year`).
  - Vale para qualquer proposta, não só para a própria exigência (pendência do IA14 em
    `ai.pt-BR.md`).
- **A paz assinada** entre os líderes acaba a guerra de todos os membros, como antes.
- **A tela** (`bf-client`, `treaty_view::members` e "A paz das duas coalizões" na proposta
  recebida). Na proposta de paz das duas coalizões, a mesa mostra, membro por membro, de cada
  lado:
  - a sua parte: as cláusulas que o nomeiam, ou "só o fim da guerra";
  - a conta dele, já com o fim da guerra, e quanto o fim da guerra vale;
  - para cada membro do lado do jogador sem jogador, se aceita a sua parte. Se recusa, a tela
    mostra o termo que mais pesou e avisa que a paz não é assinada.
  - As colunas "dá" passam a ler o lado inteiro ("O lado da França dá"). A proposta que já
    traz o lado do jogador como lado A não é mais invertida. Antes, a cláusula de um membro
    (`Side::Parties`) caía na coluna errada.
  - Prints 431 (`tests/shots_coalition_peace.rs`). Teste de layout e do leitor em
    `tests/coalition_peace_layout.rs`: França e Bélgica contra a Tchecoslováquia, com a Bélgica
    pagando três vezes o que o fim da guerra lhe vale, por isso ela recusa.
- **Fica para depois:**
  - a paz em separado (item 4) e a cláusula de não paz em separado (item 5);
  - a resposta de um membro jogador que não é o destinatário (a tela pede a resposta dele; hoje
    só os membros sem jogador respondem).

**Medida** (`tests/coalition_peace.rs`; França e Bélgica contra a Tchecoslováquia em fevereiro de
1925):
- **O fim da guerra:** vale 9,84 bilhões para a França e 2,00 bilhões para a Bélgica, contra 0
  para a Grã-Bretanha em paz.
  - A França pagando 1.000 para sair: recusado sem a chave, assinado com ela.
- **Cada membro:**
  - A paz das duas coalizões é assinada; a Bélgica, que nenhuma cláusula nomeia, aceita pelo
    fim da guerra.
  - Com a Bélgica pagando três vezes o que o fim da guerra lhe vale, ela recusa, e a proposta
    não é assinada, embora a França aceite.
- **O pedido de paz:** com `ai_peace`, a Tchecoslováquia pede a paz antes de maio de 1925 e a
  guerra acaba nas duas rodadas.
  - Sem a chave, a proposta tem só a França do outro lado.
  - Com a chave, tem a França e a Bélgica.

### A fazer: a IA recusa a própria vitória (pendência do thread dos tratados, aberta pela guerra)

A IA avalia a proposta de paz só pela conta da cláusula (`treaty_table::respond`, que chama
`account`), sem olhar a guerra que ela própria está fazendo pela mesma exigência. Por isso pode
recusar exatamente a vitória pela qual luta.
- **Caso reproduzível** (`crates/bf-sim/tests/war_colonial.rs`, com o contorno desligado):
  1. A Argélia se revolta contra a França em 1925.
  2. O Saara (`DZA-SUD`) proclama.
  3. O apoio do país novo cai abaixo de 300, e ele propõe à França a `Union`, que é a exigência
     da própria guerra.
  4. A conta da França dá a união do Saara como negativa: a soberania e o custo de uma região
     pobre. A resposta é `Refused(None)`.
  5. A recusa entra no período de espera, e a guerra não acaba.
- **Contorno no #241:** na guerra colonial, a rendição da colônia executa a demanda direto por
  `treaty_exec`, sem passar pela mesa. Na guerra comum o defeito continua.
- **Correção proposta, para o thread dos tratados:** a parte que declarou aceita a sua demanda, ou
  uma parte dela (`part_of`), quando a recebe como paz da guerra em curso. A conta dela deve somar
  o fim da guerra (o custo semanal que para e o apoio que deixa de cair), e não só a cláusula.
- **Corrigido atrás da chave `ai_peace` (IA14, desligada):** com a chave, `treaty_table::week_with`
  responde `Accept` antes da conta quando a proposta vem do lado `side_b` de uma guerra em curso
  para o lado `side_a` e é a demanda da guerra ou `part_of` dela (`treaty_table::own_victory`).
  A conta que soma o fim da guerra fica para depois. Ver `ai.pt-BR.md`, IA14.

## 13. Interface: a mesa de negociação, em Agendas

A mesa não é um painel à parte: é uma **decisão rara da janela de Agendas (J)**, como libertar
território, responder à exigência de independência e mobilizar (regra do dono: decisão rara fora
do fluxo comum, `wiki/o-que-o-jogador-decide.md`). Teclado primeiro, os dois idiomas em
`assets/i18n/{en,pt-BR}/treaties.ftl`, os mesmos componentes da janela de demanda
(`screens/demand.rs`: situação, conta, respostas com o preço à vista).

### Onde entra cada decisão

| Decisão | Entrada em Agendas | Comando | Ponto de restauração |
|---|---|---|---|
| Propor um acordo | Decisões → "Propor acordo a {país selecionado}…" (como "Exigir de…" na crise); sem país selecionado, a lista com busca da escolha de país (Ctrl+F) → a mesa | `ProposeTreaty { proposal }` | não |
| Responder a uma proposta recebida | Decisões → "{país} propõe um acordo" (com prazo, em semanas) → a mesa, só leitura do lado dele | `AnswerProposal { id, answer: Accept \| Refuse \| Counter(proposal) }` | não |
| Honrar ou não uma chamada de defesa | Decisões → "{aliado} chama: {agressor} o atacou" → as duas saídas e o preço de cada uma | `AnswerCall { war, agreement, clause, honour }` | sim (motivo "guerra") |
| Denunciar um acordo | Diplomacia → acordos em vigor → "Denunciar…" (pelo prazo de aviso; fora dele é quebra, e a tela diz) | `Denounce { agreement }` | sim |
| Renegociar uma dívida | Governo → Dívidas entre governos → "Renegociar" abre a mesa já com a cláusula `revise_debt` | `ProposeTreaty` | não |

Fora das decisões, a seção **Diplomacia** das Agendas lista os acordos do país: em vigor (com as
cláusulas contínuas e o teste de cada uma), propostos (com o prazo) e encerrados, e as quebras
(a data, a cláusula, quem quebrou e a causa que deu). Cada linha abre o registro do acordo.

### A mesa

```text
┌ Agendas › Propor acordo ─ Alemanha ⇄ França, Reino Unido ────────────── [Esc] voltar ┐
│ Situação: França reconhece a Alemanha · dívida da Alemanha com a França 22 % do PIB  │
│           acordos em vigor entre as partes: nenhum                                    │
├──────────────────────────────────────┬────────────────────────────────────────────────┤
│ A Alemanha dá                        │ França e Reino Unido dão                        │
│ ▸ Anuidade 2,0 bi até 1988           │ ▸ Fim da ocupação da Renânia, 1930              │
│   moeda: referência · adiável 1/3    │ ▸ Teto de transferência retirado                │
│ ▸ Não agressão (sem prazo)           │ ▸ Garantia da fronteira do Reno                 │
│                                      │   ⚠ sem efeito até a fase 5 (guerra)            │
│ ‹acrescentar›  ‹tirar›  ‹editar parâmetros›                                           │
├──────────────────────────────────────┼────────────────────────────────────────────────┤
│ Conta da Alemanha        −1,9 bi     │ Conta de França e Reino Unido     +2,4 bi       │
│  dinheiro (valor presente)  −2,6     │  dinheiro                          +2,6         │
│  soberania (ocupação)       +0,5     │  segurança                         −0,2         │
│  política interna           +0,2     │  confiança na Alemanha (quebras)   ×0,9         │
│ Quem é contra, na Alemanha           │ Ratificação                                     │
│  indústria pesada  −420 (imposto)    │  França: Câmara, apoio 58 % (passa de 50 %)     │
│  revisionismo      +90 de causa      │  Reino Unido: governo ratifica                  │
│ Ratificação: Reichstag, apoio 46 %   │                                                 │
│  abaixo de 50 %: assinar custa       │ Resposta provável: aceita (saldo +2,4)          │
│  3 de legitimidade                   │                                                 │
├──────────────────────────────────────┴────────────────────────────────────────────────┤
│ ‹Ctrl+Enter› propor   ‹contraproposta deles›   ‹registro›   ‹por quê›   [Esc] voltar  │
└───────────────────────────────────────────────────────────────────────────────────────┘
```

- **Teclas como no resto do cliente:** letra solta é comando global, então as ações da mesa são
  dicas de tecla (a tecla líder mostra a letra sobre cada botão; ‹…› no esboço). `Ctrl+Enter`
  propõe, como "Propor lei"; `Esc` volta; `Tab` é o foco do egui.
- **Largura:** duas colunas acima de ~680 px; abaixo, uma coluna com rolagem, como a exigência de
  independência.
- **Duas colunas, uma por lado**, na ordem das cláusulas; cada linha abre os parâmetros
  (setas mudam o valor, dentro dos limites do catálogo) e mostra "sem efeito até…" quando a
  frente dorme (seção 4).
- **A conta de cada lado por termo** (`ValueTerm`), com o total: é a `Valuation` que a IA usa
  (seção 10). "Resposta provável" é a conta do outro lado, à vista: a IA não esconde por que
  aceita ou recusa.
- **Quem é contra** em cada país, com o motivo (seção 8), e a ratificação: quem aprova, o apoio, o
  limiar e o custo de assinar abaixo dele.
- **Recusa explicada:** uma cláusula que a regra não permite (sem reconhecimento mútuo, seção 6;
  frente que não existe) fica marcada em vermelho com o motivo, e "propor" fica desligado até ela
  sair.
- **A chamada de defesa** usa a mesma janela em modo de decisão: o aliado, o agressor, a cláusula,
  se ela está suspensa (`TreatyState::suspended`: o outro quebrou antes, então não honrar não é
  quebra), e as duas saídas com o preço de cada uma: honrar entra na guerra (mobilização, custo
  semanal); não honrar grava a quebra (`record_breach`, causa do traído e, quando o dono decidir
  P1–P3, a reputação).

### O fluxo, passo a passo

**1. O que o jogador põe na mesa.**
- **Partes:** o país do jogador e um outro (o selecionado), num lado cada. Multilateral (Locarno,
  o acordo das dívidas com vários credores) entra depois: o contrato já aceita lados com vários
  países, a tela começa com dois.
- **Cláusulas:** qualquer uma do catálogo (`clauses.ron`), em qualquer coluna. "Dar" põe o
  jogador como quem dá; "pedir" põe o outro. Os parâmetros vêm do catálogo, com mínimo, máximo,
  passo e unidade (a acrescentar ao catálogo).
- **Prazo e aviso:** "sem prazo" por padrão. O prazo vai de 1 a 99 anos, e o aviso para denunciar
  de 0 ao prazo.
- **O que a mesa recusa antes de enviar,** com o motivo na linha (seção 13, "Recusa explicada"):
  - cláusula contínua sem reconhecimento mútuo;
  - cessão ou união com mais de um dador ou recebedor;
  - parâmetro fora do limite;
  - proposta idêntica recusada há menos de 6 meses.

  Cláusula dormente pode ir: fica no acordo e diz por que dorme.

**2. A vida de uma proposta** (`TreatyState::proposals`).
```text
Rascunho (só no cliente) ─Ctrl+Enter→ Enviada ─resposta→ Aceita → Assinada → (ratificação) → Em vigor
                                         │                  └─ ratificação falha → Recusada (motivo)
                                         ├─ Recusada (termo que mais pesou)
                                         ├─ Contraproposta (até 3 rodadas) ─→ Enviada, com os lados trocados
                                         └─ Prazo vencido (4 semanas) → Recusada
```
- O prazo de resposta é de 4 semanas, como as exigências de independência (escolha de desenho).
- A IA responde na primeira semana: a conta é a mesma todo dia, então esperar não muda nada.
- A resposta do jogador a uma proposta da IA aparece em Decisões, com o prazo contando.
- Aceita, ela vira acordo pela ponte que já existe (`treaty_exec::settle` e `queue`). As cláusulas
  de uma vez agem na assinatura; as contínuas ficam em `agreements`.

**3. Como a IA avalia e responde** (seção 10).
- `evaluate(world, proposta, lado)` dá o saldo por termo. A IA **aceita** quando o saldo do seu
  lado é positivo e a sua ratificação passa (seção 8).
- Na **contraproposta**, a IA parte da proposta recebida e mexe no mínimo:
  1. Escolhe a cláusula de pior termo para ela, a de maior valor negativo no seu saldo.
  2. Se essa cláusula tem parâmetro numérico (anuidade, prazo, juro, teto), reduz o valor ao ponto
     em que o saldo fica zero, se ele estiver dentro do limite do catálogo.
  3. Se não tiver parâmetro, ou o limite não alcançar, tira a cláusula.
  4. Se o saldo continua negativo, repete com a próxima, até 3 mudanças.
  5. Se ainda assim não fecha, **recusa**, com o termo que mais pesou.

  Ela nunca acrescenta o que ninguém pediu. A busca é determinística: a ordem das cláusulas, o
  maior valor primeiro, e o empate pela ordem do catálogo.
- **Ratificação abaixo do limiar:** a IA recusa (decisão 5, `PlayerOnly`). O jogador pode assinar
  pagando a legitimidade que a tela mostra.
- **Propostas da IA ao jogador** na fase 4 são só as da seção 10: a revisão pedida pelo devedor
  em aperto, as cláusulas de volta pedidas pelo súdito e o reconhecimento pedido pelo país novo.
  Cada uma tem a causa medida na decisão.

**4. A chamada de defesa** (W4 da guerra, `TreatyState::duties`).
- O aliado recebe a chamada como decisão, com prazo de 2 semanas e ponto de restauração.
- Se a cláusula está suspensa (`suspended`), a tela diz por quê, e não honrar não custa nada.
- Se não está, "não honrar" grava a quebra (`record_breach`, `CallUnanswered`) e mostra a causa
  que o traído ganha. A reputação entra quando o dono decidir P1–P3.
- A IA honra sempre, até a fase 6.

**5. Denunciar.**
- Dentro do prazo de aviso, a denúncia encerra o acordo no fim do aviso, sem quebra.
- Acordo sem aviso (0), ou antes do prazo fixo: a tela avisa que é quebra de todas as cláusulas
  que o país dá, com a causa de cada parte e o valor.

### O que a simulação precisa para a mesa (fatia seguinte)

- **Uma leitura sem custo no tick**, `treaty::proposal_view(world, &Proposal) -> ProposalView`,
  refeita a cada mudança do rascunho (o cliente manda o rascunho ao fio da simulação, como na
  crise): por lado, a `Valuation` por termo e o total; quem é contra, com o motivo e o peso; a
  ratificação (quem aprova, o apoio, o limiar, o custo de assinar abaixo); e, por cláusula, se é
  proibida (chave do motivo) e se a frente dorme (chave da frente). A mesma leitura serve à
  chamada de defesa e à seção "Quem entraria" da crise (`TreatyState::duties`).
- **Os limites de cada parâmetro no catálogo** (`clauses.ron`: mínimo, máximo, passo, unidade),
  para o editor da mesa não repetir números no cliente. Hoje o catálogo só tem chave, execução,
  frentes, soberania, grupos e fonte.

- `TreatyState::proposals`: propostas pendentes, com prazo em semanas; recusa por prazo vencido.
- Comandos `ProposeTreaty`, `AnswerProposal`, `AnswerCall`, `Denounce`, validados no tick como os
  outros (o jogador e a IA pelo mesmo comando).
- `evaluate` (seção 10) já existe; falta a ratificação (seção 8) ligada às leis em vigor.
- A IA responde no mesmo tick semanal pela mesma conta.

## 14. O que cada cláusula precisa das outras frentes

| Precisa | Existe hoje | Quem faz |
|---|---|---|
| Dívida em moeda estrangeira | sim: `Money::debt_fx`, em referência, credor anônimo; calote e prêmio prontos | economia (3c) |
| Credor nomeado | não; `Money::claims` agregado decidido no #90 | **este trabalho** (livro), combinado com fronteiras parte B (decisão 1) |
| Operações de fronteira | desenhadas; no tick na parte B, com `DebtTerm` e `TechniqueTerm` | fronteiras parte B |
| Vínculo de súdito | `borders::Subject` e `overlord_of` na parte B; tipo em `countries.ron` | fronteiras parte B; regra de saída aqui |
| Tarifa no comércio | não: comércio em pool sem tarifa; tarifa de 1925 é dado | fase 4, frente de comércio (ainda sem thread) |
| Regime monetário | dado (`regime_on`); `exchange_target` sem regime | fase 4, frente de moeda (ainda sem thread) |
| Frota, exército, bases, guarnição | dado de 1925 (`forces.rs`); fora do tick | guerra (fase 5) |
| Zonas e estreitos com `holders` | dado e derivado do dono (`sea.rs`) | pronto; a cláusula `base`/`passage` vira a fonte dos `holders` |
| Escada de crise e casus belli | desenho (`war.pt-BR.md`) | fase 5 |
| Grupos de interesse e postura | sim (`Politics::score`, apoio dos grupos) | pronto; dois efeitos novos (`sovereignty`, `burden`) |
| Movimento de independência no súdito | sim (mede leis coloniais do suserano) | pronto |
| Comunidades (cláusula de minorias) | entrando nos pops | comunidades |
| Capital estrangeiro (proteção) | contrato fora do tick | fase 4 |

## 15. Decisões (decidido em 2026-11-17)

**Todas decididas em 2026-11-17, como recomendado:** 1, 2 e 7 pelo orquestrador (técnicas); 3,
4, 5 e 6 pelo dono. As quatro do dono ficam como chave em `data/diplomacy/clauses.ron`, bloco
`policy`, com os valores decididos: `subject_exit: PressureOverControl`,
`recognition_default: AllExceptListed`, `ratify_below_threshold: PlayerOnly`,
`war_debts_1925: true`. Na decisão 6, o efeito no placar de Alemanha, Reino Unido e França fica
anotado como dependência, não como meta.

Cada uma com recomendação, teste e custo de manter.

1. **Livro de dívidas entre Estados como fonte da verdade.** Recomendação: um livro com credor e
   devedor nomeados (seção 5), em `GameWorld::treaties`; o `Money::claims` do #90 vira soma do
   livro em vez de campo guardado, e o `DebtTerm` da parte B escreve no livro. Alternativa: só o
   agregado, e a reparação não sabe a quem se deve (sem moratória de um credor, sem perdão de
   Lausanne). Teste: soma mundial de dívida menos créditos entre Estados = 0 e dinheiro igual,
   antes e depois de cada cláusula e de cada semana; 100 anos de determinismo com o livro
   povoado. Custo: um sistema semanal pequeno; combinar o formato com o thread das fronteiras
   antes de a parte B fixar `claims`.
2. **Unidade do saldo.** Recomendação: dinheiro em valor presente mais termos sem preço
   (soberania, segurança, política) convertidos por pesos declarados em `rules.ron`, todos à vista.
   Alternativa: pontos abstratos de "interesse". Teste: mesma proposta, mesmo mundo, mesma
   resposta; trocar os lados troca o sinal. Custo: os pesos são de equilíbrio (depois da fase 6).
3. **Saída do súdito antes da guerra existir.** Recomendação: na fase 4, saída negociada e
   denúncia aceita só quando a pressão passa o controle (com a cláusula de base contando como
   guarnição fixa); denúncia contra controle maior fica recusada, com a conta na tela, até a fase 5
   transformá-la em crise. Alternativa: denúncia livre já (sem custo até a fase 5, explorável).
   Teste: súdito com movimento forte e suserano em crise fiscal sai; o mesmo súdito com suserano
   estável não sai; Iugoslávia sem base sai antes da Hungria com base. Custo: uma regra mensal por
   súdito (menos de 30).
4. **Reconhecimento.** Recomendação: guardar só os pares que não se reconhecem; 1925 quase todo
   reconhecido, com as exceções históricas do cenário; país novo reconhecido só por quem assinou a
   criação; "não reconhecido" derivado (parcela do PIB mundial). Teste: país saído por movimento
   não recebe empréstimo de governo nem assina aliança até ser reconhecido; o mercado anônimo
   continua. Custo: uma lista e uma verificação na proposta.
5. **Ratificação.** Recomendação: pela máquina da política, com limiar por forma de governo; o
   **jogador** pode ratificar contra o limiar, pagando legitimidade; a IA não ratifica abaixo do
   limiar (Versalhes nos Estados Unidos). Alternativa: ratificação automática. Teste: o mesmo
   acordo passa numa autocracia e falha numa república com os grupos contra. Custo: dois efeitos
   novos em `politics::EFFECTS` e pesos por cláusula em `clauses.ron`.
6. **Dívidas de guerra no cenário de 1925.** Recomendação: entram no livro **por cima** dos 25 %
   + 5 % genéricos: a reparação alemã pelo calendário Dawes (principal: os títulos A e B de 1921;
   50 bilhões de marcos-ouro; os 82 bilhões
   dos títulos C entram como parte nominal), com o calendário Dawes (1 bilhão de marcos no ano de 1924–25,
   subindo a 2,5 bilhões no quinto ano), as dívidas interaliadas já acertadas em 1925 (Reino Unido aos
   Estados Unidos, 1923) e as não acertadas como dívida sem calendário até um acordo. Muda o placar
   da Alemanha, do Reino Unido e da França; pela regra do dono, a dependência fica anotada e não
   vira meta. Alternativa: começar sem elas e criar só por acordo jogado. Teste: livro de 1925 soma
   o que a fonte diz; Alemanha paga a anuidade Dawes em 1925–28. Custo: dado com fonte por linha.
7. **Nome do dado.** `clauses.ron` e `Clause` em vez de `articles.ron`: evita o vocabulário de
   outro jogo. Custo: nenhum.

## 16. Fontes

Fatos tirados de textos de tratados e de páginas públicas; a Wikipedia em inglês (CC BY-SA 4.0)
é usada só para fatos, com o artigo e a seção. Marcado **[conferir]**: número que a pesquisa não
confirmou no texto e que não entra em `data/` antes de conferido.

### Reparação e dívida

- **Versalhes, parte VIII** (1919): art. 231–235, anexo II §13 (unanimidade para cancelar), §16
  (juro de 5 %), §17–18 (sanção). Texto: Avalon Project, Yale,
  <https://avalon.law.yale.edu/imt/partviii.asp>.
- **Cronograma de Londres** (1921-05-05): 132 bilhões de marcos-ouro; títulos A e B, 50 bilhões,
  a dívida exigível; C, o restante, sem juro nem calendário. Calendário de 2 bilhões por ano mais
  26 % das exportações. Falta declarada em 1923-01-09 e ocupação do Ruhr em 1923-01-11. Total pago
  até 1932: 20,598 bilhões de marcos-ouro. WP "World War I reparations" (London Schedule of
  Payments; German defaults; Amount paid by Germany). Divisão A 12 / B 38 **[conferir]**.
- **Plano Dawes** (1924-08-16, em vigor 1924-09-01): anuidade de 1 bilhão subindo a 2,5 bilhões no
  quinto ano, sem total; garantias em alfândega, álcool, tabaco, açúcar, ferrovias e hipoteca
  industrial; empréstimo externo de 800 milhões; Comitê de Transferência; saída do Ruhr até
  1925-08-25. WP "Dawes Plan". Degraus: relatório do Primeiro Comitê de Peritos, seção X, em
  *Federal Reserve Bulletin*, maio de 1924, p. 365 (repetidos na p. 354).
- **Plano Young** (assinado 1930-01-20, em vigor 1930-05-17, retroativo a 1929-09-01): 36 bilhões
  de Reichsmarks até 1988; parte incondicional em divisas (cerca de 600 milhões por ano) e parte
  adiável; BIS no lugar da Comissão; empréstimo Young de 1,47 bilhão a 5,5 %; Renânia evacuada até
  1930-06-30. WP "Young Plan" (The Plan; Subsequent events).
- **Moratória Hoover** (proposta 1931-06-20) e **Lausanne** (1932-06-16 a 07-09; 3 bilhões finais
  em títulos ao BIS; vigência condicionada a acerto com os Estados Unidos, que não veio; nunca
  ratificado). WP "Hoover Moratorium"; "Lausanne Conference of 1932" (Result and consequences).
- **Dívidas interaliadas:** acordo britânico de 1923 (3 % por 10 anos, 3,5 % depois); França,
  Mellon–Bérenger (1926, ratificado 1929); falta francesa em 1932-12-15; Johnson Act (1934).
  WP "Mellon–Berenger Agreement"; "Johnson Act"; FRUS 1934,
  <https://history.state.gov/historicaldocuments/frus1934v01/d442>. Principal e prazo (US$ 4,6
  bilhões, 62 anos) **[conferir]**.
- **Haiti** (ordenança de 1825-04-17): 150 milhões de francos pelo reconhecimento, reduzidos a 90
  em 1838; empréstimo de 30 milhões (24 recebidos). The New York Times, "The Ransom" (2022-05-20) e
  os dados em <https://github.com/nytimes/haiti-debt>; WP "Haiti indemnity controversy". Fim dos
  pagamentos (1888 ou 1947) **[conferir]**.
- **Indonésia**, Mesa Redonda de Haia (1949): dívida colonial assumida, repudiada em 1956. WP
  "Dutch–Indonesian Round Table Conference". Valor (4,3 ou 4,5 bilhões de florins) **[conferir]**.
- **Filipinas:** Tratado de Manila (1946-07-04), Bell Trade Act (preferência tarifária, peso a 2
  por dólar, paridade de direitos), Acordo de Bases (1947, 99 anos; 25 pelo Ramos–Rusk de 1966;
  renovação recusada pelo Senado filipino em 1991-09-16). WP "Bell Trade Act"; "United States
  bases in the Philippines".
- **Evian** (1962-03-18): Mers-el-Kébir por 15 anos, sítios do Saara, garantias aos europeus por
  3 anos, cooperação. WP "Évian Accords". Saída de Mers-el-Kébir (1967 ou 1968) **[conferir]**.
- **Lancaster House** (1979-12-21): terra só de vendedor voluntário por 10 anos, 20 % das cadeiras
  por 7. WP "Lancaster House Agreement"; N. Kriger (2007).

### Segurança e armas

- **Locarno** (assinado 1925-12-01, em vigor 1926-09-14): garantia das fronteiras ocidentais,
  Reino Unido e Itália garantidores, Renânia desmilitarizada; remilitarização em 1936-03-07. Texto:
  <https://avalon.law.yale.edu/20th_century/locarno_001.asp>; WP "Locarno Treaties".
- **Washington** (1922-02-06, em vigor 1923-08-17): capitais 525/525/315/175/175 mil t, porta-aviões
  135/135/81/60/60 mil t, art. XIX (não fortificação no Pacífico); denúncia japonesa 1934-12-29.
  WP "Washington Naval Treaty"; <https://history.state.gov/milestones/1921-1936/naval-conference>.
- **Londres** 1930 e 1936; **anglo-germânico** de 1935 (35 %, submarinos 45 %). WP "London Naval
  Treaty", "Second London Naval Treaty", "Anglo-German Naval Agreement".
- **Kellogg–Briand** (1928), **Molotov–Ribbentrop** (1939: 10 anos + 5 tácitos), **OTAN** (1949,
  art. 5, 12, 13), **Varsóvia** (1955, art. 4 e 11). Avalon: `kbpact.asp`, `nonagres.asp`,
  `nato.asp`, `warsaw.asp` em <https://avalon.law.yale.edu/20th_century/>. Não agressão
  soviético-polonesa (1932): WP. Garantia britânica à Polônia (1939): Avalon `wwii/blbk19.asp`.
- **Convenção de Viena sobre o Direito dos Tratados** (1969), art. 60: suspensão por violação
  substancial. UN Treaty Series, vol. 1155.

### Reconhecimento

- **Doutrina Stimson** (1932-01-07) e **Relatório Lytton** (adotado 1933-02-24, 42 a 1). WP
  "Stimson Doctrine"; "Lytton Report".
- **Montevidéu** (1933-12-26), art. 1, 3, 8 e 11. Avalon `intam03.asp`.
- **Doutrina Hallstein** (1955–1969/72) e **Tratado Básico** (1972-12-21). WP "Hallstein
  Doctrine"; "Basic Treaty, 1972".
- **China e Taiwan:** Resolução 2758 da ONU (1971-10-25, 76–35–17); Comunicado de Xangai
  (1972-02-28); reconhecimento americano em 1979-01-01; quem reconhece a República da China: 71
  (1969), 23 (1986), 12 (hoje). WP "Foreign relations of Taiwan"; "United Nations General Assembly
  Resolution 2758". Contagens intermediárias **[conferir]**.
- **Diretrizes da Comunidade Europeia** (1991-12-16) e **Comissão Badinter**, pareceres 1 a 3. WP
  "Arbitration Commission of the Peace Conference on Yugoslavia"; EJIL vol. 4 (1993),
  <http://www.ejil.org/pdfs/4/1/1209.pdf>.

### Sujeição, uniões, bases

- **Estatuto de Westminster** (1931-12-11), s. 2, 4, 10; adoção pela Austrália (1942) e Nova
  Zelândia (1947). <https://www.legislation.gov.uk/ukpga/Geo5/22-23/4>; WP "Statute of Westminster
  1931" (Adoption).
- **Pacto da Liga**, art. 22 (mandatos A, B, C). Avalon `leagcov.asp`.
- **Tratado anglo-iraquiano** (1930-06-30, 25 anos: aliança, bases de Shaibah e Habbaniya,
  trânsito). WP "Anglo-Iraqi Treaty (1930)".
- **Protocolo Japão–Manchukuo** (1932-09-15). WP "Japan–Manchukuo Protocol". Cartas anexas
  **[conferir]**.
- **Egito:** declaração unilateral de 1922-02-28 (quatro pontos reservados) e tratado de 1936 (até
  10 mil soldados na zona do canal). WP "Unilateral Declaration of Egyptian Independence";
  "Anglo-Egyptian treaty of 1936".
- **Pacto de Varsóvia e satélites:** tropas soviéticas na RDA e na Hungria (acordos de 1957),
  Tchecoslováquia (1968); Doutrina Brejnev (1968); "doutrina Sinatra" (1989-10-25). WP "Group of
  Soviet Forces in Germany", "Southern Group of Forces", "Brezhnev Doctrine", "Sinatra Doctrine".
  Efetivos na Polônia e na Tchecoslováquia **[conferir]**.
- **Finlândia:** tratado de 1948 (10 anos, renovado); Porkkala devolvida em 1956. WP
  "Finno-Soviet Treaty of 1948"; "Porkkala Naval Base".
- **Ruptura Tito–Stalin** (1948-06-28). WP "Tito–Stalin split".
- **Emenda Platt** (tratado de 1903-05-22, art. I–VII; revogada em 1934-05-29). Avalon
  `dip_cuba002.asp`; <https://history.state.gov/milestones/1899-1913/platt>.
- **Uniões:** Zollverein (1834), Benelux (1944/1948), CEE (1957; tarifa externa comum em
  1968-07-01), franco CFA (1945; conta de operações, depósito de reservas **[conferir]**), área da
  libra (1931, formal em 1939), União Monetária Latina (1865–1927), critérios de Maastricht (1992).
  WP, artigo de cada uma.
- **Bases e passagem:** Constantinopla (1888), Hay–Bunau-Varilla (1903; Avalon `pan001.asp`),
  Torrijos–Carter (1977), Montreux (1936: 20 anos e 2 de aviso), Destroyers for Bases (1940;
  <https://history.state.gov/milestones/1937-1945/lend-lease>), Guantánamo (Avalon
  `dip_cuba003.asp`), Diego Garcia. WP, artigo de cada um.
- **Compra de território:** Alasca (1867, US$ 7,2 milhões;
  <https://history.state.gov/milestones/1866-1898/alaska-purchase>), Ilhas Virgens (1917, US$ 25
  milhões; <https://history.state.gov/milestones/1914-1920/virgin-islands>).

## 17. Etapa 2: ordem e testes

Ordem justificada pela dependência (o que menos depende da guerra primeiro):

1. **Contrato** (`treaty.rs`: `Treaty`, `Clause`, `ClauseKind`, `Proposal`, `Valuation`;
   `clauses.ron`) e **conversão dos 58 tratados de 1925**, com o teste de 1925 ampliado. Fora do
   tick; hash igual ao da `main`.
2. **Livro de dívidas** no tick (serviço semanal, teto de transferência, calote integrado), com as
   dívidas de guerra de 1925 se a decisão 6 for sim. Teste de conservação por cláusula e por semana.
3. **Reconhecimento** e a cláusula `recognition` com o que ela bloqueia.
4. **Proposta, avaliação, ratificação** (comando, `evaluate`, postura dos grupos), com as três
   propostas da IA da seção 10.
5. **Súditos:** feixes, controle e pressão, saída negociada e denúncia.
6. Tarifa, moeda, capital: quando as frentes de comércio e moeda entrarem. Militares: fase 5.

Cada PR de simulação: determinismo de 100 anos (`--check-determinism` com troca de threads e
`--save-at 1975-01-01` recarregado com o mesmo hash), save antigo carregando, CPU de 10 anos contra
a `main`, conservação de dívida e dinheiro antes e depois de cada cláusula.
