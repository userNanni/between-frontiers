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
ato (escolha de desenho). Os países fora da tabela não tinham lei; para Mônaco e Andorra não há
fonte. **Suíça: nada.** A lei de 17/10/1924 só vigora em 15/4/1925
([Fedlex](https://www.fedlex.admin.ch/eli/oc/41/235_239_233/de)). Aqui só entram nome e data da
norma, que são fatos; nenhum texto foi copiado. "Que a cita" quer dizer que a página é um documento
oficial posterior, não a publicação original.

| País | Norma | Página | Condições da página |
|---|---|---|---|
| GBR | Unemployment Insurance Act 1920, 9/8/1920 | [Hansard, sanção real](https://api.parliament.uk/historic-hansard/commons/1920/aug/09/royal-assent) | © UK Parliament; termos não abertos. Só nome, data e link |
| IRL | Unemployment Insurance Act 1923, n.º 17 | [Irish Statute Book](https://www.irishstatutebook.ie/eli/1923/act/17/enacted/en/print) | CC BY 4.0 |
| ITA | R.D.L. 19/10/1919 n.º 2214; R.D. 30/12/1923 n.º 3158 | [Normattiva](https://www.normattiva.it/uri-res/N2Ls?urn:nir:stato:regio.decreto:1923-12-30;3158) | reprodução livre com a fonte |
| AUT | Lei de 24/3/1920, StGBl. 153 | [Parlamento, 987 der Beilagen](https://www.parlament.gv.at/dokument/KN/I-KN/987/imfname_719992.pdf), que a cita | sem licença expressa para o PDF |
| POL | Lei de 18/7/1924, Dz.U. 67 poz. 650 | [Dziennik Ustaw](https://api.sejm.gov.pl/eli/acts/DU/1924/650) | ato normativo fora do direito autoral ([lei polonesa, art. 4](https://api.sejm.gov.pl/eli/acts/DU/2025/24/text.pdf)) |
| SOV | Código do Trabalho da RSFSR, 9/11/1922, SU 1922 n.º 70, art. 903 | [Biblioteca de Documentos Históricos](https://docs.historyrussia.org/ru/nodes/496422-kodeks-zakonov-o-trude-rsfsr-v-redaktsii-1922-g-9-noyabrya-1922-g) | não achada |
| FRA | Decreto de 9/9/1905 | sem página oficial aberta; data pelo [BLS, *Bulletin* 544 (1931)](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0544_1931.pdf) | publicação do governo dos EUA; termos não achados na página |
| BEL | Decreto real que cria o Fonds national de crise, 30 ou 31/12/1920 | Câmara: [30/12](https://www.dekamer.be/FLWB/pdf/digidoc/DPS/K3202/K32020927/K32020927.pdf) e [31/12](https://www.lachambre.be/doc/flwb/pdf/digidoc/DPS/K3100/K31001748/K31001748.pdf) | atos oficiais fora do direito autoral na lei belga; termos da Câmara não achados |
| NLD | Decreto real de 2/12/1916, Staatsblad 522 | [Nationaal Archief, inventário 2.15.01](https://www.nationaalarchief.nl/onderzoeken/archief/2.15.01/download/pdf) | CC0 para os inventários, com exceções não conferidas |
| FIN | Decreto de 2/11/1917, 95/1917 | [Finlex](https://www.finlex.fi/fi/lainsaadanto/saadoskokoelma/1917/95-004) | CC BY 4.0 |
| NOR | Lei n.º 3 de 6/8/1915 | [Norsk Lovtidende](https://www.nb.no/items/URN:NBN:no-nb_digitidsskrift_2015110481243_001?page=694) | domínio público |
| DEN | Lei de 22/12/1921 | [Betænkning 345 (1964)](https://bitfinder.kb.dk/kuana-dab/0275e481-d307-4469-8480-91dffaebd8de), que a cita | não achada |
| ESP | R.D. 18/3/1919 e 27/4/1923 | Gaceta: [1919](https://www.boe.es/gazeta/dias/1919/03/19/pdfs/GMD-1919-78.pdf) e [1923](https://www.boe.es/gazeta/dias/1923/04/28/pdfs/GMD-1923-118.pdf) | livre com citação |
| LUX | Lei e ordem de 6/8/1921 | Mémorial: [lei](https://legilux.public.lu/eli/etat/leg/loi/1921/08/06/n4/jo) e [ordem](https://legilux.public.lu/eli/etat/leg/agd/1921/08/06/n2/jo) | CC BY 4.0 |
| GER | Verordnung über Erwerbslosenfürsorge, texto de 16/2/1924 | [RGBl. I p. 127, fac-símile](https://commons.wikimedia.org/wiki/File:Deutsches_Reichsgesetzblatt_24T1_014_0127.jpg) | domínio público |
| DNZ | Lei de 28/3/1922 | [Kreisblatt Großes Werder, 5/3/1931](https://dlibra.bibliotekaelblaska.pl//Content/68767/PDF/09_400.pdf), que a cita | não achada |
| CZE | Lei 322/1921, de 12/8/1921 | [documento parlamentar 4634](https://www.psp.cz/eknih/1920ns/ps/tisky/t4634_00.htm), que a cita | livre com citação |
| SWE | Notificação real de 7/7/1922, SFS 1922:419 | Prop. 1926:213 (weburn.kb.se), que a cita | livre com citação; cobertura não confirmada |
| SAA | Ordenança de 23/9/1924 | [Amtsblatt 28/1924](https://www.amtsblatt.uni-saarland.de/hefte/1924/1924-028.pdf) | restritiva: só nome, data e link |

A Espanha é a mais incerta: as fontes da época divergem sobre o alcance do subsídio às caixas.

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
