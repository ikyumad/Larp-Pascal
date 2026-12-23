# Como as versões do Larp Pascal são lançadas

Toda versão segue o mesmo padrão do Larp-Navi: uma tag, um ZIP único que é só extrair e abrir, um `SHA256SUMS.txt` e notas em português e inglês.

| Item | Padrão |
|---|---|
| Tag | `vX.Y`, ou `vX.Y-betaN` enquanto não foi testada no jogo |
| ZIP | `Larp-Pascal-<tag>-GTX10.zip`, com uma pasta só dentro |
| Verificação | `SHA256SUMS.txt` na release (ZIP, `larp.exe` e launcher) e `Verificar arquivos.cmd` dentro do ZIP |
| Notas | `pacote/notas/<tag>.md`: o que muda, instalação, testes feitos, limites e SHA-256 |

## Passo a passo

1. Atualize `README.md`, `README.en.md`, `pacote/LEIA-ME.txt`, `pacote/README.txt` e crie `pacote/notas/<tag>.md`.
2. Rode os testes e grave tudo num commit. O empacotador recusa mudanças sem commit.
3. Compile o `larp.exe` com `--remap-path-prefix`, para o caminho da sua pasta não ficar dentro dele.
4. Monte o pacote:
   ```powershell
   .\tools\release\empacotar.ps1 -Versao v1.0-beta1 -Exe <larp.exe> -Base <pacote base> -Strip <strip.exe>
   ```
   Ele para se um arquivo da base não for idêntico ao original, ou se encontrar saves, logs, configuração pessoal, arquivo do jogo ou caminho de usuário.
5. Extraia o ZIP numa pasta nova e teste antes de publicar.
6. Suba o commit e a tag, e publique a release com o ZIP, o `SHA256SUMS.txt` e as notas de `dist\`. Betas vão como **Pre-release**.

Só anuncie ganho de FPS que foi medido no jogo.
