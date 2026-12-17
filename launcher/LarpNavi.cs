// Larp-Navi.exe - launcher de um clique (para a Steam) do pacote Larp-RDNA1-Final.
// Faz o mesmo que "Jogar - RDNA1 v8 XeSS (Escolher Qualidade).cmd" com as escolhas
// [2] Xbox Series S NATIVO -> [8] AMD FSR 3.1 Native AA -> [1] Intel XeSS-FG 2x + XeLL:
//   1. data\7952987A\settings.ini no modo "stock" (guarda o ini RDNA1 em settings.rdna1.ini, como o .cmd);
//   2. reescreve user.env com as mesmas linhas;
//   3. roda bin\launch.ps1 -SeriesS (sem janela de console), espera o jogo fechar e devolve o codigo de saida.
// Tudo relativo a pasta do proprio exe. Log do launcher: logs\larp-navi-launcher.log.
// Sem game-dir.txt valido (primeira vez), pede antes a pasta do jogo e grava o game-dir.txt (como o configure.cmd).
// O codigo comum com o Larp-Navi Seletor.exe esta em LarpNaviCore.cs.
//
// Opcao escondida (teste, nao abre o jogo):
//   Larp-Navi.exe --dry-run <arquivo-user.env> [<pasta-data-7952987A>]
//   escreve o user.env que seria gerado em <arquivo>; com a pasta, aplica tambem a troca do settings.ini nela.
//
// Opcao --sem-mouse (em qualquer posicao, por exemplo nas opcoes de inicializacao da Steam): desliga mouse e
// teclado no jogo (acrescenta LARP_KBM=0 ao user.env). Sem ela, o user.env gerado e o mesmo de sempre.
//
// Compilar: launcher-src\build.cmd (usa o csc.exe do .NET Framework 4 que vem com o Windows).
using System;
using System.IO;
using System.Reflection;

[assembly: AssemblyTitle("Larp-Navi")]
[assembly: AssemblyProduct("Larp-Navi")]
[assembly: AssemblyDescription("GTA VI Larp-Navi: Series S nativo + FSR 3.1 Native AA + XeSS-FG 2x")]
[assembly: AssemblyVersion("1.0.0.0")]
[assembly: AssemblyFileVersion("1.0.0.0")]

static class LarpNavi
{
    const string EnvHeader = "# Gerado automaticamente pelo Larp-Navi.exe (mesmo preset do seletor RDNA1 v16: 2 / 8 / 1)";

    [STAThread]
    static int Main(string[] args)
    {
        bool semMouse = LarpCore.TirarSemMouse(ref args);
        var escolha = new Escolha(2, 8, 1, semMouse);

        if (args.Length >= 2 && args[0] == "--dry-run")
        {
            try
            {
                LarpCore.WriteEnv(Path.GetFullPath(args[1]), LarpCore.EnvLines(escolha, EnvHeader));
                if (args.Length >= 3) LarpCore.ApplySettings(Path.GetFullPath(args[2]), escolha.PresetMode);
                return 0;
            }
            catch (Exception e)
            {
                Console.Error.WriteLine("dry-run: " + e.Message);
                return 2;
            }
        }

        string root = LarpCore.PastaDoExe();
        if (!LarpCore.GarantirPastaDoJogo(root)) return 0;
        return LarpCore.Jogar(root, "Larp-Navi.exe", "larp-navi-launcher.log", EnvHeader, escolha, args);
    }
}
