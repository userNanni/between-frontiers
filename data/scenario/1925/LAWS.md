# Cenário de 1925: leis vigentes

`laws.ron` (formato `bf_sim::politics::ScenarioLawsFile`) dá, para cada um dos 83 países de
`countries.ron`, a lei de cada grupo do catálogo (`data/politics/laws.ron`) em 1º de janeiro de
1925, e uma lista de mudanças datadas depois disso, só como referência. Licença dos dados: CC BY-SA
4.0. Desenho e regras: `docs/politics.pt-BR.md`.

## Método

- **A lei escrita, não a prática.** Onde as duas se afastam muito (o voto do negro no Sul dos EUA,
  a jornada de oito horas na Alemanha depois de 1923, o seguro social português de 1919), a lei
  vale e a fonte diz a diferença. Quem a contorna é a simulação, pelos efeitos de outras leis
  (segregação, polícia, corrupção).
- **Modelos e substituições.** Sete modelos cobrem o comum; cada país troca o que diverge e cita
  as leis de todas as trocas e as mais importantes do modelo. Sem modelo, o país lista as 21 leis
  (EUA e Índia).
- **Ditadura em 1º de janeiro de 1925 conta como ditadura:** Espanha (Primo de Rivera), Chile
  (junta de 1924), Venezuela (Gómez), Albânia (Zogu). A Itália ainda é parlamentar nesse dia; as
  leis fascistíssimas vêm no histórico.
- **Leis dirigidas** (nacionalidade oficial, segregação, leis de passe, exclusão racial, lei
  religiosa, ateísmo de Estado) ficam com `targets` vazio até o catálogo de comunidades existir;
  a fonte diz em palavras quem é o alvo (negros americanos, africanos, mestiços e indianos na
  África do Sul, aborígines na Austrália, povos indígenas no Canadá e na Libéria, judeus na
  Hungria, curdos na Turquia, ainos no Japão, eslavos e alemães nas novas províncias italianas).
- **Colônias:** as 13 metrópoles com `colonies: Some` têm também governo e trabalho coloniais.

## Fontes

As fontes são os próprios atos (constituições, leis, decretos e tratados da época), citados por
nome e data no campo `source` de cada país e de cada mudança. Atos legais são fatos; nada foi
copiado de texto de terceiros. Não se usou base de dados NC nem GPL.

## Desemprego (lista `added`, chave `unemployment_law_apart`)

Conta a norma nacional que em 1/1/1925 já dava direito a auxílio ou subsídio, sem depender de outro
ato (escolha de desenho). Os países fora da tabela não têm linha em `added`; para Mônaco e Andorra
não há fonte. **Suíça: nada.** A lei de 17/10/1924 só vigora em 15/4/1925
([Fedlex](https://www.fedlex.admin.ch/eli/oc/41/235_239_233/de)).

"Fonte do dado" é de onde saem nome, data e degrau, com a licença conferida. "Leitura" é só um link:
dela nada entra no dado. Nenhum texto foi copiado. "Que a cita" quer dizer que a página é um
documento oficial posterior, não a publicação original.

"Domínio público (EUA)": o boletim 544 (julho de 1931) e a *Monthly Labor Review* são do Bureau of
Labor Statistics, e os relatórios por país do boletim são de cônsules do Departamento de Estado (p. 1).
Obra do governo federal não tem direito autoral nos EUA
([17 U.S.C. § 105](https://www.law.cornell.edu/uscode/text/17/105),
[Department of Labor](https://www.dol.gov/general/aboutdol/copyright)). O PDF do boletim não traz
aviso de direitos, e a página de direitos do BLS recusou o acesso (403).

Quem conferiu a licença: "lida" quer dizer que a página dos termos foi aberta e lida pela thread de
calibração; "só pelo agente", que só o agente de pesquisa a abriu. Em Irlanda, Polônia, Finlândia e
Noruega o dado vem do BLS, e a publicação nacional é a segunda fonte. A atribuição de cada página está
em `SOURCES.md`, seção "Unemployment laws".

| País | Norma | Fonte do dado | Licença da fonte | Quem conferiu a licença | Leitura |
|---|---|---|---|---|---|
| GBR | Unemployment Insurance Act 1920, em vigor em 8/11/1920 | [*Monthly Labor Review*](https://fraser.stlouisfed.org/title/monthly-labor-review-6130/october-1920-608037), p. [802]; [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 277 e 304 | domínio público (EUA) | lida | [Hansard](https://api.parliament.uk/historic-hansard/commons/1920/aug/09/royal-assent) |
| IRL | Leis britânicas de 1911 e 1920, mantidas; Unemployment Insurance Act 1923, n.º 17 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 304; 2ª fonte: [Irish Statute Book](https://www.irishstatutebook.ie/eli/1923/act/17/enacted/en/print) | domínio público (EUA); CC BY 4.0 | BLS: lida; 2ª fonte: só pelo agente | a mesma |
| ITA | R.D.L. 19/10/1919 n.º 2214; R.D. 30/12/1923 n.º 3158 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 308; [Normattiva](https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:regio.decreto:1923-12-30;3158) | domínio público (EUA); reprodução livre com a fonte ([nota legal](https://www.normattiva.it/staticPage/legal)) | lida | a mesma |
| AUT | Lei de 24/3/1920 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 179 | domínio público (EUA) | lida | [Parlamento, 987 der Beilagen](https://www.parlament.gv.at/dokument/KN/I-KN/987/imfname_719992.pdf), que a cita |
| POL | Lei de 18/7/1924, Dz.U. 67 poz. 650 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 333; 2ª fonte: [Dziennik Ustaw](https://api.sejm.gov.pl/eli/acts/DU/1924/650) | domínio público (EUA); ato normativo fora do direito autoral ([lei polonesa, art. 4](https://api.sejm.gov.pl/eli/acts/DU/2025/24/text.pdf)) | BLS: lida; 2ª fonte: só pelo agente | a mesma |
| SOV | Código do Trabalho da RSFSR, ordem de 9/11/1922 | [*Monthly Labor Review*](https://fraser.stlouisfed.org/title/monthly-labor-review-6130/july-1923-608076), p. 212 a 219 | domínio público (EUA) | lida | [Biblioteca de Documentos Históricos](https://docs.historyrussia.org/ru/nodes/496422-kodeks-zakonov-o-trude-rsfsr-v-redaktsii-1922-g-9-noyabrya-1922-g) |
| FRA | Decreto de 9/9/1905 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 236 | domínio público (EUA) | lida | a mesma |
| BEL | Decreto real do fim de dezembro de 1920 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 194 (30/12) | domínio público (EUA) | lida | Câmara: [30/12](https://www.dekamer.be/FLWB/pdf/digidoc/DPS/K3202/K32020927/K32020927.pdf) e [31/12](https://www.lachambre.be/doc/flwb/pdf/digidoc/DPS/K3100/K31001748/K31001748.pdf) |
| NLD | Decreto real de 2/12/1916 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 317 | domínio público (EUA) | lida | [Nationaal Archief, inventário 2.15.01](https://www.nationaalarchief.nl/onderzoeken/archief/2.15.01/download/pdf) |
| FIN | Decreto de 2/11/1917, 95/1917 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 227; 2ª fonte: [Finlex](https://www.finlex.fi/fi/lainsaadanto/saadoskokoelma/1917/95-004) | domínio público (EUA); CC BY 4.0 | BLS: lida; 2ª fonte: só pelo agente | a mesma |
| NOR | Lei n.º 3 de 6/8/1915 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 328; 2ª fonte: [Norsk Lovtidende](https://www.nb.no/items/URN:NBN:no-nb_digitidsskrift_2015110481243_001?page=694) | domínio público (EUA); domínio público | BLS: lida; 2ª fonte: só pelo agente | a mesma |
| DEN | Lei de 22/12/1921 | [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 215 | domínio público (EUA) | lida | [Betænkning 345 (1964)](https://bitfinder.kb.dk/kuana-dab/0275e481-d307-4469-8480-91dffaebd8de), que a cita |
| ESP | R.D. 18/3/1919 e 27/4/1923 | Gaceta: [1919](https://www.boe.es/gazeta/dias/1919/03/19/pdfs/GMD-1919-78.pdf) e [1923](https://www.boe.es/gazeta/dias/1923/04/28/pdfs/GMD-1923-118.pdf) | reutilização livre com citação ([BOE](https://www.boe.es/informacion/aviso_legal/)) | lida | a mesma |
| LUX | Lei e ordem de 6/8/1921 | Mémorial: [lei](https://legilux.public.lu/eli/etat/leg/loi/1921/08/06/n4/jo) e [ordem](https://legilux.public.lu/eli/etat/leg/agd/1921/08/06/n2/jo) | CC BY 4.0, escrita no próprio documento | lida | a mesma |
| GER | Verordnung über Erwerbslosenfürsorge, texto de 16/2/1924 | [RGBl. I p. 127, fac-símile](https://commons.wikimedia.org/wiki/File:Deutsches_Reichsgesetzblatt_24T1_014_0127.jpg) | ato oficial sem direito autoral ([UrhG § 5](https://www.gesetze-im-internet.de/urhg/__5.html)) | lida | a mesma |
| DNZ | Lei de 28/3/1922, Gesetzblatt n.º 19, p. 91 | [Gesetzblatt für die Freie Stadt Danzig, fac-símile](https://www.freecitysourcebook.com/uploads/2/6/1/2/26123343/1922_no_19.pdf) | ato oficial sem direito autoral (UrhG § 5); o [site](https://www.freecitysourcebook.com/) declara domínio público | lida | a mesma |
| CZE | Lei 322/1921, de 12/8/1921 | [documento parlamentar 4634](https://www.psp.cz/eknih/1920ns/ps/tisky/t4634_00.htm), que a cita; [BLS 544](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf), p. 203 | livre com citação ([Câmara](https://www.psp.cz/sqw/hp.sqw?k=1300)); domínio público (EUA) | lida | a mesma |
| SWE | Notificação real de 7/7/1922, SFS 1922:419 | [Prop. 1926:213](https://data.riksdagen.se/dokument/DN30213), que a cita | livre com citação ([Riksdag](https://data.riksdagen.se/)) | lida | a mesma |
| SAA | Ordenança da decisão de 23/9/1924, em vigor em 15/9/1924 | [Kreisblatt de Ottweiler, 14/10/1924](https://digital.sulb.uni-saarland.de/viewer/fulltext/1905214480_1924/138/) | Public Domain Mark 1.0 | lida | [Amtsblatt 28/1924](https://www.amtsblatt.uni-saarland.de/hefte/1924/1924-028.pdf) |

Onde as fontes divergem:

- **Espanha, a mais incerta:** os decretos da Gaceta subsidiam as sociedades que seguram contra o
  desemprego; o BLS 544 (p. 350) diz que não havia sistema
  definido em lei até 1931. Sem o subsídio às caixas, a Espanha também ficaria sem lei.
- **Bélgica:** a data é 30 ou 31/12/1920, conforme o documento.
- **Luxemburgo:** o seguro da lei nunca foi posto em prática (BLS 544, p. 315); o degrau vem da ordem
  de socorro, em vigor desde 14/8/1921.
- **Tchecoslováquia:** as caixas subsidiadas, votadas em 1921, só começam em 1/4/1925.

## Confiança

- **Alta:** voto, igreja e Estado, serviço militar, leis de passe e de imigração, tratados de
  capitulação e de tarifa, e as datas do histórico que são marcos conhecidos (propiska
  1932-12-27, hukou 1958-01-09, Nuremberg 1935-09-15, Wagner Act 1935-07-05, Influx Control 1986).
- **Média:** jornada de trabalho e previdência nos países pequenos, radiodifusão onde ainda não
  havia rádio (vale a regra que a lei ou o regime dava), regime de terras fora da Europa.
- **Conferidas em 2026-11-16** por busca: Terra Nova (lei do voto feminino em vigor em
  1925-04-03, não 04-13), Trade Unions Act indiano (sancionado 1926-03-25, em vigor 1927-06-01),
  Uruguai (Ley 8927 de 1932-12-16), Sümerbank (1933-07-11), Pérsia (lei do serviço militar de
  junho de 1925; o dia 6 é a conversão de 16 Khordad 1304, a conferir), Colômbia (Acto Legislativo
  1 de 1936-08-05 existe; que ele tenha dado o voto a todos os homens, a conferir no texto).
- **A conferir antes de ligar:** o restante das datas do histórico, contra o Diário Oficial de
  cada país ou o Wikidata (CC0).
