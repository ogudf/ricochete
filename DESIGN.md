# Ricochete: documento de design

## A ideia em uma frase
Você é uma faísca numa arena. Puxa com o dedão, solta, e sai ricocheteando pelas paredes, destruindo inimigos em cadeia.

## Por que é divertido
- Um único gesto (puxar e soltar), que se aprende em 5 segundos.
- Cada tiro é uma pequena aposta: o ângulo certo limpa meia tela.
- Combos fazem som, tremor e números subirem cada vez mais.
- A cada onda você escolhe um poder, então cada partida fica diferente.

## Controles (celular em pé, uma mão)
- Arraste em qualquer lugar para mirar, na direção oposta ao lançamento, como um estilingue.
- Uma linha pontilhada mostra a trajetória e o primeiro ricochete.
- Enquanto você mira, o tempo fica em câmera lenta (gasta a barra de foco).
- Solte para lançar. Toque em pausa no canto superior.

## Regras
- Em movimento, a faísca é uma arma: atravessa e causa dano.
- Parada ou lenta, ela é vulnerável.
- Você tem 3 vidas. Após levar dano, fica 1,5 s invencível.
- Cada abate no mesmo lançamento aumenta o combo (x1, x2, x3...).
- Um abate recarrega o lançamento, então dá para encadear no ar. Sem abate, há uma espera curta.

## Inimigos
| Inimigo | Comportamento | Vida | Aparece na onda |
|---|---|---|---|
| Vagante | Flutua devagar na sua direção | 1 | 1 |
| Dardo | Mira, avisa com uma linha e avança | 1 | 3 |
| Escudo | Só toma dano pelas costas ou após ricochete | 2 | 4 |
| Atirador | Fica longe e dispara bolas lentas | 2 | 6 |
| Divisor | Vira dois pequenos ao morrer | 2 | 7 |
| Chefe: Colmeia | Grande, solta vagantes, fases | 20+ | 5, 10, 15 |

## Poderes (escolha 1 entre 3 após cada onda)
Rastro de fogo, Raio em cadeia, Explosão no ricochete, Faísca maior, Lançamento mais forte, Foco extra, Vida extra, Escudo, Ímã de fragmentos, Clone, Onda de choque ao parar, Crítico.
Os poderes repetidos sobem de nível (até 3) e há combinações fortes, como Fogo + Raio.

## Progressão
- Uma partida dura de 4 a 8 minutos.
- Vencer a onda 15 é a vitória. Depois há o modo infinito.
- Fragmentos coletados desbloqueiam cores da faísca e melhorias pequenas permanentes, salvas no aparelho.
- Recorde de pontos e de combo na tela inicial.

## Balanceamento (valores iniciais)
- Onda 1: 4 inimigos. Cada onda soma cerca de 2, com teto de 24 na tela.
- Novo inimigo é sempre apresentado sozinho antes de vir misturado.
- Meta: um jogador novo chega à onda 5; um bom vence em algumas tentativas.
- Vou ajustar os números com um robô que joga milhares de ondas simuladas, além de testes no navegador.

## Visual e som
- Fundo escuro, formas neon, partículas, tremor de tela e pausa de impacto.
- Sons sintetizados no próprio jogo, sem arquivos, com tom que sobe no combo.
- Vibração no celular (opcional).

## Técnica
- Rust compilado para WebAssembly, desenho em Canvas 2D, sem motor externo.
- Instalável na tela inicial e funciona offline.
- Textos em português.

## Publicação
- Repositório: `ogudf/ricochete`, com GitHub Pages em `ogudf.github.io/ricochete`.
- Atenção: daqui eu só consigo criar repositório **privado**. Para ficar público, talvez você precise mudar a visibilidade no GitHub (leva um minuto). Te aviso na hora.

## Pronto quando
- Roda liso no celular, com tutorial de 3 passos na primeira partida.
- Menu, pausa, fim de jogo, opções de som e vibração.
- Balanceamento testado e publicado.
