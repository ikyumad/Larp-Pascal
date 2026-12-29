// Codigo comum do Larp Pascal.exe. Adaptado do Larp-Navi v17.0 (kazin1898, GPL) pelo adapt.py.
// Gera user.env, aplica settings.ini/settings.mode (sem nunca tocar em saves), inicia bin\launch.ps1
// e atualiza o pacote pela ultima release do GitHub (ikyumad/Larp-Pascal).
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.Globalization;
using System.IO;
using System.Net;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows.Forms;

// Configuracao completa:
//   Preset: 1 = Leve, 2 = Series S Nativo, 3 = Series X Nativo, 4 = Performance
//   Resolution: "1280x720", "1664x936", "1920x1080", "2560x1440"
//   UpscalerEngine: "xess", "fsr", "off" (TAAU nativo)
//   UpscalerScale: "ultra performance", "performance", "balanced", "quality", "ultra quality", "native", "default"
//   Fg: 0 = Off, 1 = XeSS 2x, 2 = XeSS 3x, 3 = XeSS 4x, 4 = MVFG 3x, 5 = MVFG 4x, 6 = MVFG 6x, 7 = FSR 2x, 8 = MVFG 2x
//   SemMouse: desliga mouse e teclado no jogo (LARP_KBM=0)
//   SkipUntouchedLists: LARP_OPT_SKIP_UNTOUCHED_LISTS=1 (padrao v17 ON)
//   OneQueue: LARP_ONE_QUEUE=1 (avancado, padrao OFF)
//   CardTimes: modo medicao, abre bin\launch-medir.ps1 (nunca fica salvo)
sealed class Escolha
{
    public static readonly string[] ResolucoesValidas = { "1280x720", "1664x936", "1920x1080", "2560x1440" };
    public static readonly string[] EscalasValidas = { "ultra performance", "performance", "balanced", "quality", "ultra quality", "native" };

    public readonly int Preset, Fg;
    public readonly string Resolution;
    public readonly string UpscalerEngine, UpscalerScale;
    public readonly bool SemMouse, SkipUntouchedLists, OneQueue, CardTimes;
    // Detalhe dos objetos em 0,75 nos presets nativos: o jogo o escolhe para 1080p, e com upscaler renderizamos menos.
    public bool DetalhePareado = true;
    // So quando o upscaler renderiza bem menos que a saida; em TAAU, Ultra Qualidade e Native AA nao ha o que parear.
    public bool UsaDetalhePareado
    {
        get { return DetalhePareado && UpscalerEngine != "off" && UpscalerScale != "native" && UpscalerScale != "ultra quality"; }
    }

    // Campos derivados para user.env / settings.ini / dry-run
    public readonly string PresetMode, PresetLabel, ConsoleArg;
    public readonly string UpscalerLabel;
    public readonly string FgGen = "off", FgMult = "off", XessFgNum = "", FgLabel = "Desligado - FPS nativo";

    // Construtor principal v17 (suporta todas as combinacoes de motor + escala + resolucao + MVFG 2x).
    public Escolha(
        int preset,
        string upscalerEngine,
        string upscalerScale,
        int fg,
        string resolution = "1920x1080",
        bool semMouse = false,
        bool skipUntouchedLists = true,
        bool oneQueue = false,
        bool cardTimes = false)
    {
        if (preset < 1 || preset > 4) throw new ArgumentException("preset vai de 1 a 4, nao " + preset);
        if (fg < 0 || fg > 8) throw new ArgumentException("frame gen vai de 0 a 8, nao " + fg);

        Preset = preset;
        Fg = fg;
        Resolution = NormalizarResolucao(resolution);
        SemMouse = semMouse;
        SkipUntouchedLists = skipUntouchedLists;
        OneQueue = oneQueue;
        CardTimes = cardTimes;

        string eng = (upscalerEngine ?? "xess").Trim().ToLowerInvariant();
        if (eng != "xess" && eng != "fsr" && eng != "off") eng = "xess";
        UpscalerEngine = eng;

        if (eng == "off")
        {
            UpscalerScale = "default";
        }
        else
        {
            string sc = (upscalerScale ?? "quality").Trim().ToLowerInvariant();
            if (Array.IndexOf(EscalasValidas, sc) < 0) sc = "quality";
            UpscalerScale = sc;
        }

        switch (preset)
        {
            case 1: PresetMode = "rdna1"; PresetLabel = "Leve - Series S com cortes"; ConsoleArg = "-SeriesS"; break;
            case 2: PresetMode = "stock_s"; PresetLabel = "Xbox Series S NATIVO - Igual ao console"; ConsoleArg = "-SeriesS"; break;
            case 3: PresetMode = "stock_x"; PresetLabel = "Xbox Series X NATIVO - Sem cortes"; ConsoleArg = ""; break;
            default: PresetMode = "performance"; PresetLabel = "Performance - Tudo no low"; ConsoleArg = "-SeriesS"; break;
        }

        if (UpscalerEngine == "off")
        {
            UpscalerLabel = "TAAU Nativo do Console - sem FG";
        }
        else
        {
            string engineName = UpscalerEngine == "fsr" ? "AMD FSR 3.1" : "XeSS";
            UpscalerLabel = engineName + " " + LabelEscala(UpscalerScale);
        }

        if (!TemFg) return;
        switch (fg)
        {
            case 1: FgGen = "xess"; FgMult = "2x"; XessFgNum = "2"; FgLabel = "Intel XeSS-FG 2x + XeLL"; break;
            case 2: FgGen = "xess"; FgMult = "3x"; XessFgNum = "3"; FgLabel = "Intel XeSS-FG 3x + XeLL"; break;
            case 3: FgGen = "xess"; FgMult = "4x"; XessFgNum = "4"; FgLabel = "Intel XeSS-FG 4x + XeLL"; break;
            case 4: FgGen = "mvfg"; FgMult = "3x"; FgLabel = "MVFG 3x real"; break;
            case 5: FgGen = "mvfg"; FgMult = "4x"; FgLabel = "MVFG 4x real"; break;
            case 6: FgGen = "mvfg"; FgMult = "6x"; FgLabel = "MVFG 6x real"; break;
            case 7: FgGen = "fsr"; FgMult = "2x"; FgLabel = "AMD FSR 3.1 FG 2x"; break;
            case 8: FgGen = "mvfg"; FgMult = "2x"; FgLabel = "MVFG 2x real"; break;
        }
    }

    // Construtor de compatibilidade com teclas legadas (preset 1-4, upscaler 1-8, fg 0-8).
    public static Escolha FromLegacy(int preset, int upscaler, int fg, bool semMouse = false, string resolution = "1920x1080", bool skipUntouchedLists = true)
    {
        if (upscaler < 1 || upscaler > 8) throw new ArgumentException("upscaler vai de 1 a 8, nao " + upscaler);
        string eng = "xess";
        string sc = "quality";
        switch (upscaler)
        {
            case 1: sc = "ultra performance"; break;
            case 2: sc = "performance"; break;
            case 3: sc = "balanced"; break;
            case 4: sc = "quality"; break;
            case 5: sc = "ultra quality"; break;
            case 6: sc = "native"; break;
            case 7: eng = "off"; sc = "default"; break;
            default: eng = "fsr"; sc = "native"; break;
        }
        return new Escolha(preset, eng, sc, fg, resolution, semMouse, skipUntouchedLists, false, false);
    }

    public static string NormalizarResolucao(string r)
    {
        if (string.IsNullOrEmpty(r)) return "1920x1080";
        string t = r.Trim().ToLowerInvariant();
        if (t == "720p") return "1280x720";
        if (t == "936p" || t == "900p") return "1664x936";
        if (t == "1080p") return "1920x1080";
        if (t == "1440p") return "2560x1440";
        if (Array.IndexOf(ResolucoesValidas, t) >= 0) return t;
        return "1920x1080";
    }

    public static string LabelEscala(string sc)
    {
        switch (sc)
        {
            case "ultra performance": return "Ultra Performance - 33%";
            case "performance": return "Performance - 50%";
            case "balanced": return "Balanceado - 58%";
            case "quality": return "Qualidade - 67%";
            case "ultra quality": return "Ultra Qualidade - 77%";
            case "native": return "Native AA - 100%";
            default: return "Padrao";
        }
    }

    public static double PercentualEscala(string sc)
    {
        switch (sc)
        {
            case "ultra performance": return 0.3333;
            case "performance": return 0.50;
            case "balanced": return 0.58;
            case "quality": return 0.6667;
            case "ultra quality": return 0.77;
            default: return 1.0;
        }
    }

    public bool TemFg { get { return UpscalerEngine != "off"; } }

    public int LegacyUpscalerCode
    {
        get
        {
            if (UpscalerEngine == "off") return 7;
            if (UpscalerEngine == "fsr" && UpscalerScale == "native") return 8;
            switch (UpscalerScale)
            {
                case "ultra performance": return 1;
                case "performance": return 2;
                case "balanced": return 3;
                case "quality": return 4;
                case "ultra quality": return 5;
                default: return 6;
            }
        }
    }

    public string Codigo
    {
        get
        {
            return Preset + " / " + UpscalerEngine + ":" + UpscalerScale + " / " + (TemFg ? Fg.ToString() : "0") + " @ " + Resolution;
        }
    }

    public string Resumo
    {
        get
        {
            return "Preset: " + PresetLabel + " | Res: " + Resolution + " | Upscaler: " + UpscalerLabel + " | FG: " + FgLabel;
        }
    }

    // Aceita legado ("2/8/1", "1/7") ou v17 ("2/fsr:quality/8@1920x1080").
    public static Escolha Parse(string s)
    {
        string raw = s.Trim();
        string res = "1920x1080";
        int at = raw.IndexOf('@');
        if (at >= 0)
        {
            res = NormalizarResolucao(raw.Substring(at + 1));
            raw = raw.Substring(0, at).Trim();
        }
        string[] p = raw.Split(new[] { '/', ',', ' ' }, StringSplitOptions.RemoveEmptyEntries);
        if (p.Length == 1 && p[0].Length > 1)
        {
            p = new string[p[0].Length];
            for (int i = 0; i < p.Length; i++) p[i] = raw[i].ToString();
        }
        if (p.Length < 2 || p.Length > 3) throw new ArgumentException("escolhas invalidas: " + s);

        int preset = int.Parse(p[0]);
        if (p[1].Contains(":"))
        {
            string[] us = p[1].Split(new[] { ':' }, 2);
            int fg = p.Length == 3 ? int.Parse(p[2]) : 0;
            return new Escolha(preset, us[0], us[1].Replace('_', ' '), fg, res);
        }
        int u = int.Parse(p[1]);
        if (p.Length == 2 && u != 7) throw new ArgumentException("falta o frame gen (0-8): " + s);
        return FromLegacy(preset, u, p.Length == 3 ? int.Parse(p[2]) : 0, false, res);
    }
}

static class LarpCore
{
    public const string AppVersion = "v1.2";
    public const string RepoOwner = "ikyumad";
    public const string RepoName = "Larp-Pascal";
    public const string StockIniLine = "; Preset NATIVO do console - todas as opcoes graficas no padrao original";
    public const string StockSIni = "; Preset NATIVO do console - todas as opcoes graficas no padrao original\r\n[untested]\r\nobject_detail_distance = 0.5\r\ntexture_upgrades_a_frame = 5\r\n";

    static readonly string[] Comuns =
    {
        "LARP_PIPELINE_NO_HOLD=1",
        "LARP_PIPELINE_WAIT_MS=4",
        "LARP_PRELOAD_THREADS=6",
        "LARP_LASTING_LIVE_WAIT_MS=16",
        "LARP_CULL_FIRST=1",
        "LARP_MESH_FAST=1",
        "LARP_MESH_FAST_AMD=0",
        "LARP_MESH_EMU_SYNC=precise",
        "LARP_MESH_EMU_MB=4",
        "LARP_MESH_COMPACT_MB=4",
        "LARP_MESH_EMU_RING=40",
        "LARP_MESH_ROOT_DELTA=1",
        "LARP_EMPTY_WALKS=1",
        "LARP_SKIP_NORT_PROBES=0",
        "LARP_SKIP_PIPELINES=",
        "LARP_AMBIENT_HYBRID=0",
        "LARP_AMBIENT_SHADE=0",
        "LARP_AMBIENT_CHROMA_SCRUB=1",
        // Luz indireta estavel: a estimativa antiga manchava a rua de noite.
        "LARP_AMBIENT=0.72",
        "LARP_AMBIENT_STEADY=1",
        "LARP_PAGER_BACKOFF=1",
        "LARP_SUBRENDER_WORKERS=5",
        "LARP_ASYNC_COMPUTE=1",
        "LARP_BARRIER_MERGE=1",
        "LARP_SHADOW_SLABS=0",
        "LARP_OWNED_SLAB=0",
        "LARP_COMPACT_TEXTURES=1",
        "LARP_SHED_DXIL=1",
        "LARP_STREAM_NATIVE_POOL=1",
        "LARP_RDNA_FLOAT=0",
        "LARP_F16_HW_CVT=0",
        "LARP_NATIVE_F16=0",
        "LARP_COHERENT_VIEWS=smart",
        "LARP_XESS_SANITIZE=1",
        // GTX 1060 / Pascal: multiplicacao barata do PS5.
        "LARP_HOST_FLOAT=27",
        // Partes da v17 que o nosso larp.exe tem.
        "LARP_MESH_EMU_JUMBO_MB=8",
        "LARP_MESH_SPLIT_POOL=1",
        "LARP_COALESCE_LAYER_LISTS=1",
        // Braco testado em 29/12 (Rodada 43, 15 min): Present sem espera do vsync (quebra a trava de 14 FPS),
        // flush de denormais, teto do passo de simulacao (evita camera lenta abaixo de 15 FPS) e tradutor da Rodada 39.
        "LARP_NO_TEARING=1",
        "LARP_DENORMALS=flush",
        "LARP_SIM_STEP_CAP_MS=150",
        "LARP_FAST_BUF_ADDR=1",
        "LARP_SHADER_D2=1",
    };

    // Leve: so cortes de desempenho/LOD; o mundo (multidao, transito, NPCs) fica 100%.
    static readonly string[] SoRdna1 =
    {
        "LARP_SKIP_SHADOW_MESH=keep=3",
        "LARP_SKIP_SHADOW_VS=keep=3",
        "LARP_DYN_LOD=22,28,0.50,0.75",
        "LARP_MIP_BIAS=auto-soft",
    };

    // Performance: o mais leve possivel; inclui os cortes de mundo que sairam do Leve.
    static readonly string[] SoPerformance =
    {
        "LARP_SKIP_SHADOW_MESH=keep=1",
        "LARP_SKIP_SHADOW_VS=keep=1",
        "LARP_DYN_LOD=22,28,0.50,0.75",
        "LARP_MIP_BIAS=auto-soft",
        "LARP_CROWD_DENSITY=0.15",
        "LARP_TRAFFIC_DENSITY=0.20",
    };

    static readonly string[] PerformanceIniLines =
    {
        "; Preset PERFORMANCE - o mais leve possivel (todas as opcoes no low)",
        "[picture]",
        "frame_rate = 30",
        "upscaler = default",
        "upscaler_mode = default",
        "upscaler_sharpening = off",
        "frame_generation = off",
        "frame_generator = default",
        "reflex = off",
        "texture_detail = 2 levels down",
        "motion_blur = off",
        "directional_shadow_quality = low",
        "lighting_quality = low",
        "mirror_quality = low",
        "particle_quality = low",
        "subsurface_scatter_quality = low",
        "async_compute_enabled = off",
        "alpha_transmission = low",
        "decal_quality = low",
        "fur_display_quality = low",
        "grass_lod = 0.25",
        "pom_quality = low",
        "shadow_soft_shadows = low",
        "ssro_sample_count = 1",
        "vehicle_hd_count = 0",
        "water_lighting_quality = low",
        "lens_flares = off",
        "film_grain = off",
        "vignette = off",
        "[untested]",
        "global_illumination_quality = low",
        "bvh_quality = low",
        "local_shadow_quality = low",
        "reflection_quality = low",
        "tessellation = low",
        "texture_quality = low",
        "volumetrics_quality = low",
        "water_quality = low",
        "damage_models_enabled = off",
        "decoration_texture_shift = 3",
        "deepsurface_quality = low",
        "directional_screen_space_shadow_quality = 0",
        "hair_gpu_memory_budget = low",
        "hair_simulation_quality = low",
        "object_detail_distance = 0.5",
        "texture_distance_all = 0.25",
        "texture_distance_high_mat = 0.0625",
        "texture_distance_medium_mat = 0.125",
        "texture_distance_low_mat = 0.25",
        "texture_distance_buildings = 0.25",
        "texture_distance_objects = 0.25",
        "texture_distance_hd_models = 0.25",
        "texture_distance_lone_hd = 0.25",
        "texture_distance_distant = 0.5",
        "texture_distance_far_1 = 1",
        "texture_distance_far_2 = 2",
        "texture_distance_far_3 = 4",
        "texture_distance_far_4 = 8",
        "small_cull_threshold = 4",
        "texture_upgrades_a_frame = 5",
        "texture_streaming_quality = low",
        "lens_flares_screen_res_div_exponent = 4",
        "people_texture_limit = low",
        "people_props_texture_limit = low",
        "rt_directional_shadows = low",
        "rt_local_shadows = low",
        "rt_lod_light_shadows = off",
        "rt_dynamic_shadows = off",
        "shadow_alpha_shadow_quality = low",
        "shadow_alpha_tinted_shadows = off",
        "shadow_grass_shadows = low",
        "shadow_long_shadows = off",
        "shadow_particle_shadows = on",
        "tree_quality = low",
        "tree_tessellation_enabled = off",
        "imposter_quality = low",
        "vehicle_lod_bias = -1",
        "vehicle_texture_limit = low",
        "volumetrics_lighting_quality = low",
        "volumetrics_raymarch_resolution_unclamped = off",
        "water_reflection_res_x = 256",
        "water_reflection_res_y = 128",
        "water_reflection_ssr = off",
        "water_simulation_quality = low",
        "water_surface_wave_sim_quality = low",
        "water_tessellation_quality = low",
        "weapon_texture_limit = low",
        "world_height_shadow_quality = 0",
        "map_msaa = off",
        "vrs_enabled = off",
        "timecycle_quality = low",
        "texture_level_bias = 1",
    };

    static string PerformanceIni()
    {
        return string.Join("\r\n", PerformanceIniLines) + "\r\n";
    }

    [DllImport("user32.dll")]
    static extern bool AllowSetForegroundWindow(int processId);

    public static bool IdiomaPadraoIngles()
    {
        try
        {
            string name = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName;
            return !string.Equals(name, "pt", StringComparison.OrdinalIgnoreCase);
        }
        catch { return false; }
    }

    public static string PastaDoExe()
    {
        return Path.GetDirectoryName(Path.GetFullPath(Assembly.GetEntryAssembly().Location));
    }

    public const string ExeDoJogo = "game_scarlett_master.exe";

    public static bool GarantirPastaDoJogo(string root, bool en = false)
    {
        string arquivo = Path.Combine(root, "game-dir.txt");
        string atual = LerPastaDoJogo(arquivo);
        if (atual != null && TemJogo(root, atual)) return true;

        Application.EnableVisualStyles();
        if (atual != null)
        {
            MessageBox.Show(
                en
                    ? ("The game folder saved in game-dir.txt does not contain " + ExeDoJogo + ":\n\n" + atual + "\n\nPlease pick the game folder again.")
                    : ("A pasta do jogo salva em game-dir.txt n\u00e3o tem o " + ExeDoJogo + ":\n\n" + atual + "\n\nEscolha a pasta do jogo de novo."),
                "Larp Pascal", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
        return EscolherPastaDoJogo(root, en);
    }

    public static bool EscolherPastaDoJogo(string root, bool en)
    {
        string arquivo = Path.Combine(root, "game-dir.txt");
        string atual = LerPastaDoJogo(arquivo);
        string inicial = atual != null && Directory.Exists(atual)
            ? atual
            : (Directory.GetParent(root) != null ? Directory.GetParent(root).FullName : root);
        while (true)
        {
            string titulo = en
                ? ("Larp Pascal: select the game folder (containing " + ExeDoJogo + ")")
                : ("Larp Pascal: escolha a pasta do jogo (a que tem o " + ExeDoJogo + ")");
            string okLabel = en ? "Use this folder" : "Usar esta pasta";
            string pasta = SeletorDePasta.Escolher(titulo, inicial, okLabel);
            if (pasta == null) return false;
            if (TemJogo(root, pasta))
            {
                File.WriteAllText(arquivo, Path.GetFullPath(pasta) + "\r\n", new UTF8Encoding(true));
                return true;
            }
            MessageBox.Show(
                en
                    ? ("Could not find " + ExeDoJogo + " in:\n\n" + pasta + "\n\nPlease select the folder containing this file.")
                    : ("N\u00e3o achei o " + ExeDoJogo + " em:\n\n" + pasta + "\n\nEscolha a pasta do jogo que tem esse arquivo."),
                "Larp Pascal", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            inicial = pasta;
        }
    }

    public static string LerPastaDoJogo(string arquivo)
    {
        try
        {
            if (!File.Exists(arquivo)) return null;
            using (var r = new StreamReader(arquivo, Encoding.Default, true))
            {
                string linha = r.ReadLine();
                linha = linha == null ? "" : linha.Trim();
                return linha.Length > 0 ? linha : null;
            }
        }
        catch { return null; }
    }

    public static bool TemJogo(string root, string pasta)
    {
        try { return File.Exists(Path.Combine(Path.Combine(root, pasta), ExeDoJogo)); }
        catch { return false; }
    }

    public static List<string> EnvLines(Escolha e, string cabecalho)
    {
        var l = new List<string>();
        l.Add(cabecalho);
        l.Add("# " + e.Resumo);
        foreach (string line in Comuns)
        {
            if (e.PresetMode == "performance" && line.StartsWith("LARP_SKIP_NORT_PROBES=", StringComparison.Ordinal))
                l.Add("LARP_SKIP_NORT_PROBES=1");
            else
                l.Add(line);
        }
        l.Add("LARP_OPT_SKIP_UNTOUCHED_LISTS=" + (e.SkipUntouchedLists ? "1" : "0"));
        if (e.OneQueue) l.Add("LARP_ONE_QUEUE=1");
        l.Add("LARP_CARD_TIMES=0");
        if (e.PresetMode == "rdna1") l.AddRange(SoRdna1);
        else if (e.PresetMode == "performance") l.AddRange(SoPerformance);
        l.Add("LARP_RESOLUTION=" + e.Resolution);
        if (e.UpscalerEngine == "off")
            l.Add("LARP_UPSCALER=off");
        else
        {
            l.Add("LARP_UPSCALER=" + e.UpscalerEngine);
            l.Add("LARP_UPSCALER_SCALE=" + e.UpscalerScale);
        }
        if (e.FgGen == "off")
        {
            l.Add("LARP_FRAME_GENERATION=off");
            l.Add("LARP_XESS_FG=");
        }
        else if (e.FgGen == "xess")
        {
            // Caminho testado (29/12): LARP_XESS_FG sozinho liga o XeSS-FG 2x/3x/4x (xefg.rs:161-184);
            // o settings fica com frame generation off, como no braco SHD.
            l.Add("LARP_FRAME_GENERATION=off");
            l.Add("LARP_XESS_FG=" + e.XessFgNum);
        }
        else
        {
            l.Add("LARP_FRAME_GENERATOR=" + e.FgGen);
            l.Add("LARP_FRAME_GENERATION=" + e.FgMult);
            l.Add("LARP_XESS_FG=");
        }
        l.Add("LARP_FRAME_RATE=");
        if (e.SemMouse) l.Add("LARP_KBM=0");
        return l;
    }

    public const string ArgSemMouse = "--sem-mouse";

    public static bool TirarSemMouse(ref string[] args)
    {
        var resto = new List<string>();
        bool achou = false;
        foreach (string a in args)
        {
            if (string.Equals(a, ArgSemMouse, StringComparison.OrdinalIgnoreCase)) achou = true;
            else resto.Add(a);
        }
        args = resto.ToArray();
        return achou;
    }

    public static void WriteEnv(string path, IList<string> lines)
    {
        var sb = new StringBuilder();
        foreach (string line in lines) sb.Append(line).Append("\r\n");
        File.WriteAllText(path, sb.ToString(), Encoding.ASCII);
    }

    // Troca segura de settings.ini / settings.mode com backup em settings.rdna1.ini. Saves NUNCA sao tocados.
    // stock_s = Series S nativo (settings.ini do console + detalhe 0.5 e texturas 5, as preferencias do Renan);
    // stock_x = Series X nativo (como antes: detalhe 0.75 quando pareado);
    // performance = settings.ini fixo com tudo no low; rdna1 = Leve (settings.rdna1.ini).
    public static void ApplySettings(string dataDir, string presetMode, bool detalhePareado = false)
    {
        if (!Directory.Exists(dataDir)) return;
        string curIni = Path.Combine(dataDir, "settings.ini");
        string rdna1Ini = Path.Combine(dataDir, "settings.rdna1.ini");
        string modeFile = Path.Combine(dataDir, "settings.mode");

        string prevMode = "rdna1";
        if (File.Exists(modeFile))
        {
            using (var r = new StreamReader(modeFile, Encoding.Default))
            {
                string first = r.ReadLine();
                if (!string.IsNullOrEmpty(first)) prevMode = first;
            }
        }
        bool prevStock = string.Equals(prevMode, "stock", StringComparison.OrdinalIgnoreCase);
        bool prevRdna1 = string.Equals(prevMode, "rdna1", StringComparison.OrdinalIgnoreCase);

        if (presetMode == "rdna1")
        {
            if (!prevRdna1)
            {
                if (File.Exists(rdna1Ini)) File.Copy(rdna1Ini, curIni, true);
            }
            else if (File.Exists(curIni)) File.Copy(curIni, rdna1Ini, true);
            File.WriteAllText(modeFile, "rdna1\r\n", Encoding.ASCII);
            return;
        }

        if (prevRdna1 && File.Exists(curIni)) File.Copy(curIni, rdna1Ini, true);

        if (presetMode == "performance")
        {
            File.WriteAllText(curIni, PerformanceIni(), Encoding.ASCII);
            File.WriteAllText(modeFile, "performance\r\n", Encoding.ASCII);
            return;
        }

        if (presetMode == "stock_s")
            File.WriteAllText(curIni, StockSIni, Encoding.ASCII);
        else
            File.WriteAllText(curIni, StockIniLine + "\r\n" + (detalhePareado ? "[untested]\r\nobject_detail_distance = 0.75\r\n" : ""), Encoding.ASCII);
        File.WriteAllText(modeFile, "stock\r\n", Encoding.ASCII);
    }

    public static int Jogar(string root, string exeName, string logName, string envHeader, Escolha e, string[] args, bool en = false)
    {
        string logDir = Path.Combine(root, "logs");
        string logPath = Path.Combine(logDir, logName);
        var log = new StringBuilder();
        Action<string> note = delegate(string s) { lock (log) log.AppendLine(DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss") + "  " + s); };

        int exitCode;
        var errText = new StringBuilder();
        try
        {
            note(exeName + " (" + AppVersion + ") em " + root);
            note(e.Resumo);
            if (e.SemMouse) note("Mouse e teclado: desligados (LARP_KBM=0)");
            ApplySettings(Path.Combine(root, "data", "7952987A"), e.PresetMode, e.UsaDetalhePareado);
            WriteEnv(Path.Combine(root, "user.env"), EnvLines(e, envHeader));
            note("user.env e settings.ini escritos");

            string launchPs1 = Path.Combine(root, "bin", e.CardTimes ? "launch-medir.ps1" : "launch.ps1");
            if (!File.Exists(launchPs1)) throw new FileNotFoundException("nao achei " + launchPs1);
            string ps = Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe");
            if (!File.Exists(ps)) ps = "powershell.exe";

            var argLine = new StringBuilder("-NoProfile -ExecutionPolicy Bypass -File " + Quote(launchPs1));
            if (e.ConsoleArg.Length > 0) argLine.Append(' ').Append(e.ConsoleArg);
            foreach (string a in args) argLine.Append(' ').Append(Quote(a));

            var psi = new ProcessStartInfo(ps, argLine.ToString());
            psi.UseShellExecute = false;
            psi.CreateNoWindow = true;
            psi.WorkingDirectory = root;
            psi.RedirectStandardOutput = true;
            psi.RedirectStandardError = true;

            AllowSetForegroundWindow(-1);
            note("iniciando: " + ps + " " + argLine);
            using (Process p = Process.Start(psi))
            {
                p.OutputDataReceived += delegate(object s, DataReceivedEventArgs d) { if (d.Data != null) note("ps> " + d.Data); };
                p.ErrorDataReceived += delegate(object s, DataReceivedEventArgs d)
                {
                    if (d.Data == null) return;
                    note("ps! " + d.Data);
                    lock (errText) errText.AppendLine(d.Data);
                };
                p.BeginOutputReadLine();
                p.BeginErrorReadLine();
                while (!p.WaitForExit(int.MaxValue)) { }
                Thread.Sleep(500);
                exitCode = p.ExitCode;
            }
            note("launch.ps1 terminou, codigo " + exitCode);
        }
        catch (Exception ex)
        {
            exitCode = 1;
            note("ERRO: " + ex.Message);
            lock (errText) errText.AppendLine(ex.Message);
        }

        try
        {
            Directory.CreateDirectory(logDir);
            lock (log) File.WriteAllText(logPath, log.ToString(), new UTF8Encoding(false));
        }
        catch { }

        string err;
        lock (errText) err = errText.ToString().Trim();
        if (exitCode != 0 && err.Length > 0)
        {
            if (err.Length > 1500) err = err.Substring(0, 1500) + "...";
            MessageBox.Show(
                (en ? "Failed to launch the game (exit code " : "O jogo n\u00e3o abriu (c\u00f3digo ") + exitCode + "):\n\n" + err +
                (en ? "\n\nDetails: " : "\n\nDetalhes: ") + logPath,
                "Larp Pascal", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
        return exitCode;
    }

    public static string Quote(string a)
    {
        if (a.Length > 0 && a.IndexOfAny(new[] { ' ', '\t', '"' }) < 0) return a;
        return "\"" + a.Replace("\"", "\\\"") + "\"";
    }
}

// Seletor de pastas do Windows (IFileOpenDialog com FOS_PICKFOLDERS).
static class SeletorDePasta
{
    [ComImport, Guid("DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7")]
    class FileOpenDialogCo { }

    [ComImport, Guid("42f85136-db7e-439c-85f1-e4075d135fc8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IFileDialog
    {
        [PreserveSig] int Show(IntPtr parent);
        void SetFileTypes(uint count, IntPtr specs);
        void SetFileTypeIndex(uint index);
        void GetFileTypeIndex(out uint index);
        void Advise(IntPtr sink, out uint cookie);
        void Unadvise(uint cookie);
        void SetOptions(uint options);
        void GetOptions(out uint options);
        void SetDefaultFolder(IShellItem item);
        void SetFolder(IShellItem item);
        void GetFolder(out IShellItem item);
        void GetCurrentSelection(out IShellItem item);
        void SetFileName([MarshalAs(UnmanagedType.LPWStr)] string name);
        void GetFileName([MarshalAs(UnmanagedType.LPWStr)] out string name);
        void SetTitle([MarshalAs(UnmanagedType.LPWStr)] string title);
        void SetOkButtonLabel([MarshalAs(UnmanagedType.LPWStr)] string text);
        void SetFileNameLabel([MarshalAs(UnmanagedType.LPWStr)] string label);
        void GetResult(out IShellItem item);
    }

    [ComImport, Guid("43826D1E-E718-42EE-BC55-A1E261C37BFE"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellItem
    {
        void BindToHandler(IntPtr pbc, ref Guid bhid, ref Guid riid, out IntPtr ppv);
        void GetParent(out IShellItem parent);
        void GetDisplayName(uint sigdn, [MarshalAs(UnmanagedType.LPWStr)] out string name);
    }

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = false)]
    static extern void SHCreateItemFromParsingName(string path, IntPtr pbc, ref Guid riid, out IShellItem item);

    const uint FosNoChangeDir = 0x8, FosPickFolders = 0x20, FosForceFileSystem = 0x40, FosPathMustExist = 0x800;
    const uint SigdnFileSysPath = 0x80058000;

    public static string Escolher(string titulo, string inicial, string okLabel = "Usar esta pasta")
    {
        var dlg = (IFileDialog)new FileOpenDialogCo();
        try
        {
            dlg.SetOptions(FosPickFolders | FosForceFileSystem | FosPathMustExist | FosNoChangeDir);
            dlg.SetTitle(titulo);
            dlg.SetOkButtonLabel(okLabel);
            if (Directory.Exists(inicial))
            {
                try
                {
                    Guid iid = typeof(IShellItem).GUID;
                    IShellItem pasta;
                    SHCreateItemFromParsingName(inicial, IntPtr.Zero, ref iid, out pasta);
                    dlg.SetFolder(pasta);
                }
                catch { }
            }
            if (dlg.Show(IntPtr.Zero) != 0) return null;
            IShellItem item;
            dlg.GetResult(out item);
            string caminho;
            item.GetDisplayName(SigdnFileSysPath, out caminho);
            return caminho;
        }
        finally { Marshal.ReleaseComObject(dlg); }
    }
}

// Atualizador via GitHub Releases (adaptado do Larp-Navi v17.0, kazin1898).
// Nunca toca em data\7952987A\saves, game-dir.txt, user.ps1, user.env, Larp Pascal.ini, options.ini, cache\ ou logs\.
sealed class ReleaseInfo
{
    public string Tag;
    public string HtmlUrl;
    public string AssetName;
    public string DownloadUrl;
    public string ExpectedSha256;
    public string SumsUrl;
    public bool IsNewer;
}

static class GitHubUpdater
{
    const string LatestApiUrl = "https://api.github.com/repos/" + LarpCore.RepoOwner + "/" + LarpCore.RepoName + "/releases/latest";
    public const string ReleasesPageUrl = "https://github.com/" + LarpCore.RepoOwner + "/" + LarpCore.RepoName + "/releases/latest";

    static void EnableTls12()
    {
        try { ServicePointManager.SecurityProtocol = (SecurityProtocolType)3072; }
        catch { }
    }

    public static int CompareVersions(string a, string b)
    {
        int[] pa = ParseVersionParts(a);
        int[] pb = ParseVersionParts(b);
        int n = Math.Max(pa.Length, pb.Length);
        for (int i = 0; i < n; i++)
        {
            int va = i < pa.Length ? pa[i] : 0;
            int vb = i < pb.Length ? pb[i] : 0;
            if (va != vb) return va.CompareTo(vb);
        }
        return 0;
    }

    static int[] ParseVersionParts(string tag)
    {
        if (string.IsNullOrEmpty(tag)) return new[] { 0 };
        string t = tag.Trim();
        if (t.StartsWith("v", StringComparison.OrdinalIgnoreCase)) t = t.Substring(1);
        int dash = t.IndexOf('-');
        if (dash >= 0) t = t.Substring(0, dash);
        string[] segs = t.Split('.');
        int[] nums = new int[segs.Length];
        for (int i = 0; i < segs.Length; i++)
        {
            int v;
            nums[i] = int.TryParse(segs[i], out v) ? v : 0;
        }
        return nums;
    }

    static string JsonString(string json, string key)
    {
        Match m = Regex.Match(json, "\"" + Regex.Escape(key) + "\"\\s*:\\s*\"((?:\\\\.|[^\"\\\\])*)\"");
        return m.Success ? UnescapeJson(m.Groups[1].Value) : "";
    }

    static string UnescapeJson(string s)
    {
        return s.Replace("\\/", "/").Replace("\\\"", "\"").Replace("\\\\", "\\");
    }

    // Extrai os assets (nome, url, sha256 do digest) do JSON da API sem bibliotecas externas.
    static List<string[]> ParseAssets(string json)
    {
        var list = new List<string[]>();
        int a = json.IndexOf("\"assets\"", StringComparison.Ordinal);
        if (a < 0) return list;
        int lb = json.IndexOf('[', a);
        if (lb < 0) return list;
        int rb = json.IndexOf(']', lb);
        if (rb < 0) rb = json.Length;
        string assets = json.Substring(lb, rb - lb);
        MatchCollection urls = Regex.Matches(assets, "\"browser_download_url\"\\s*:\\s*\"([^\"]+)\"");
        foreach (Match m in urls)
        {
            string url = UnescapeJson(m.Groups[1].Value);
            int start = Math.Max(0, m.Index - 3000);
            string before = assets.Substring(start, m.Index - start);
            string name = "";
            string sha = "";
            MatchCollection nms = Regex.Matches(before, "\"name\"\\s*:\\s*\"((?:\\\\.|[^\"\\\\])*)\"");
            if (nms.Count > 0) name = UnescapeJson(nms[nms.Count - 1].Groups[1].Value);
            MatchCollection shas = Regex.Matches(before, "\"digest\"\\s*:\\s*\"sha256:([0-9a-fA-F]{64})\"");
            if (shas.Count > 0) sha = shas[shas.Count - 1].Groups[1].Value.ToLowerInvariant();
            list.Add(new[] { name, url, sha });
        }
        return list;
    }

    public static ReleaseInfo ParseReleaseJson(string json, string currentVersion)
    {
        var info = new ReleaseInfo();
        info.Tag = JsonString(json, "tag_name");
        info.HtmlUrl = JsonString(json, "html_url");
        if (string.IsNullOrEmpty(info.HtmlUrl)) info.HtmlUrl = ReleasesPageUrl;

        List<string[]> assets = ParseAssets(json);
        string firstZip = null;
        foreach (string[] asset in assets)
        {
            string name = asset[0];
            string url = asset[1];
            string sha = asset[2];
            if (string.Equals(name, "SHA256SUMS.txt", StringComparison.OrdinalIgnoreCase) && info.SumsUrl == null)
                info.SumsUrl = url;
            if (!url.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)) continue;
            if (firstZip == null) firstZip = url;
            if (info.DownloadUrl == null && (name.IndexOf("GTX10", StringComparison.OrdinalIgnoreCase) >= 0 || url.IndexOf("GTX10", StringComparison.OrdinalIgnoreCase) >= 0))
            {
                info.AssetName = name;
                info.DownloadUrl = url;
                info.ExpectedSha256 = sha;
            }
        }
        if (info.DownloadUrl == null && firstZip != null)
        {
            foreach (string[] asset in assets)
            {
                if (asset[1] == firstZip)
                {
                    info.AssetName = asset[0];
                    info.DownloadUrl = asset[1];
                    info.ExpectedSha256 = asset[2];
                    break;
                }
            }
        }
        if (info.DownloadUrl != null && string.IsNullOrEmpty(info.AssetName))
        {
            int slash = info.DownloadUrl.LastIndexOf('/');
            info.AssetName = slash >= 0 ? info.DownloadUrl.Substring(slash + 1) : "Larp-Pascal-update.zip";
        }

        // Se o asset nao trouxe digest, procura o SHA-256 nas notas da release (secao "### SHA-256").
        if (string.IsNullOrEmpty(info.ExpectedSha256))
        {
            int bodyAt = json.IndexOf("\"body\"", StringComparison.Ordinal);
            string body = bodyAt >= 0 ? json.Substring(bodyAt) : json;
            Match sha = Regex.Match(body, "SHA-?256[\\s\\S]{0,400}?([0-9a-fA-F]{64})", RegexOptions.IgnoreCase);
            if (sha.Success) info.ExpectedSha256 = sha.Groups[1].Value.ToLowerInvariant();
        }

        info.IsNewer = !string.IsNullOrEmpty(info.Tag) && CompareVersions(info.Tag, currentVersion) > 0;
        return info;
    }

    static string HttpGetString(string url)
    {
        EnableTls12();
        var req = (HttpWebRequest)WebRequest.Create(url);
        req.UserAgent = "Larp-Pascal-Launcher/" + LarpCore.AppVersion;
        req.Accept = "application/vnd.github+json";
        req.Timeout = 15000;
        req.ReadWriteTimeout = 15000;
        using (var resp = (HttpWebResponse)req.GetResponse())
        using (var sr = new StreamReader(resp.GetResponseStream(), Encoding.UTF8))
            return sr.ReadToEnd();
    }

    public static ReleaseInfo CheckLatestSync()
    {
        string json = HttpGetString(LatestApiUrl);
        return ParseReleaseJson(json, LarpCore.AppVersion);
    }

    public static void CheckAsync(Action<ReleaseInfo, string> callback)
    {
        ThreadPool.QueueUserWorkItem(delegate
        {
            try
            {
                ReleaseInfo info = CheckLatestSync();
                callback(info, null);
            }
            catch (Exception ex)
            {
                callback(null, ex.Message);
            }
        });
    }

    static string ShaFromSums(string sums, string assetName)
    {
        if (string.IsNullOrEmpty(sums)) return null;
        string first = null;
        foreach (string raw in sums.Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
        {
            string line = raw.Trim();
            Match m = Regex.Match(line, "^([0-9a-fA-F]{64})\\s+\\*?(.+)$");
            if (!m.Success) continue;
            string hash = m.Groups[1].Value.ToLowerInvariant();
            if (first == null) first = hash;
            if (!string.IsNullOrEmpty(assetName) && string.Equals(m.Groups[2].Value.Trim(), assetName, StringComparison.OrdinalIgnoreCase))
                return hash;
        }
        return first;
    }

    public static bool DownloadAndApply(IWin32Window owner, string root, ReleaseInfo info, bool en)
    {
        if (info == null || string.IsNullOrEmpty(info.DownloadUrl))
        {
            try { Process.Start(info != null && !string.IsNullOrEmpty(info.HtmlUrl) ? info.HtmlUrl : ReleasesPageUrl); } catch { }
            return false;
        }

        string tempDir = Path.Combine(Path.GetTempPath(), "larp-pascal-update-" + Guid.NewGuid().ToString("N").Substring(0, 8));
        Directory.CreateDirectory(tempDir);
        string zipPath = Path.Combine(tempDir, string.IsNullOrEmpty(info.AssetName) ? "update.zip" : info.AssetName);

        using (var dlg = new UpdateProgressForm(info, zipPath, en))
        {
            if (dlg.ShowDialog(owner) != DialogResult.OK)
            {
                try { Directory.Delete(tempDir, true); } catch { }
                return false;
            }
        }

        try
        {
            byte[] header = new byte[4];
            using (var fs = File.OpenRead(zipPath))
            {
                if (fs.Read(header, 0, 4) != 4 || header[0] != 0x50 || header[1] != 0x4B || header[2] != 0x03 || header[3] != 0x04)
                    throw new InvalidDataException("ZIP header mismatch");
            }
            string expected = info.ExpectedSha256;
            if (string.IsNullOrEmpty(expected) && !string.IsNullOrEmpty(info.SumsUrl))
            {
                try { expected = ShaFromSums(HttpGetString(info.SumsUrl), info.AssetName); }
                catch { }
            }
            if (!string.IsNullOrEmpty(expected))
            {
                string got = FileSha256(zipPath);
                if (!string.Equals(got, expected, StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException("SHA-256 mismatch (" + got + " != " + expected + ")");
            }
        }
        catch (Exception ex)
        {
            try { Directory.Delete(tempDir, true); } catch { }
            MessageBox.Show(owner,
                (en ? "Update verification failed:\n\n" : "Falha ao verificar o download da atualiza\u00e7\u00e3o:\n\n") + ex.Message,
                "Larp Pascal", MessageBoxButtons.OK, MessageBoxIcon.Error);
            return false;
        }

        string psPath = Path.Combine(tempDir, "apply-update.ps1");
        string extractDir = Path.Combine(tempDir, "extract");
        int pid = Process.GetCurrentProcess().Id;
        string selfExe = Path.Combine(root, "Larp Pascal.exe");

        string script =
            "$ErrorActionPreference = 'Stop'\r\n" +
            "$pidToWait = " + pid + "\r\n" +
            "$zipPath = '" + zipPath.Replace("'", "''") + "'\r\n" +
            "$extractDir = '" + extractDir.Replace("'", "''") + "'\r\n" +
            "$targetDir = '" + root.Replace("'", "''") + "'\r\n" +
            "$tempDir = '" + tempDir.Replace("'", "''") + "'\r\n" +
            "$relaunch = '" + selfExe.Replace("'", "''") + "'\r\n" +
            "try { Wait-Process -Id $pidToWait -Timeout 15 -ErrorAction SilentlyContinue } catch {}\r\n" +
            "Start-Sleep -Milliseconds 400\r\n" +
            "Expand-Archive -LiteralPath $zipPath -DestinationPath $extractDir -Force\r\n" +
            "$src = $extractDir\r\n" +
            "$topDirs = @(Get-ChildItem -LiteralPath $extractDir -Directory)\r\n" +
            "$topFiles = @(Get-ChildItem -LiteralPath $extractDir -File)\r\n" +
            "if ($topFiles.Count -eq 0 -and $topDirs.Count -eq 1) { $src = $topDirs[0].FullName }\r\n" +
            "$skipExact = @('game-dir.txt','user.ps1','user.env','Larp Pascal.ini','options.ini')\r\n" +
            "$seedOnly = @('data\\7952987A\\settings.ini','data\\7952987A\\settings.mode','data\\7952987A\\settings.rdna1.ini','data\\7952987A\\menu_style.ini')\r\n" +
            "Get-ChildItem -LiteralPath $src -Recurse -File | ForEach-Object {\r\n" +
            "    $rel = $_.FullName.Substring($src.Length).TrimStart('\\','/')\r\n" +
            "    $relLower = $rel.ToLowerInvariant()\r\n" +
            "    if ($relLower.StartsWith('data\\7952987a\\saves\\') -or $relLower -eq 'data\\7952987a\\saves') { return }\r\n" +
            "    if ($relLower.StartsWith('cache\\') -or $relLower.StartsWith('logs\\')) { return }\r\n" +
            "    if ($skipExact -contains $rel) { return }\r\n" +
            "    $dst = Join-Path $targetDir $rel\r\n" +
            "    if (($seedOnly -contains $rel) -and (Test-Path -LiteralPath $dst)) { return }\r\n" +
            "    $parent = Split-Path -Parent $dst\r\n" +
            "    if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null }\r\n" +
            "    Copy-Item -LiteralPath $_.FullName -Destination $dst -Force\r\n" +
            "}\r\n" +
            "if (Test-Path -LiteralPath $relaunch) { Start-Process -FilePath $relaunch }\r\n" +
            "try { Remove-Item -LiteralPath $tempDir -Recurse -Force -ErrorAction SilentlyContinue } catch {}\r\n";

        File.WriteAllText(psPath, script, new UTF8Encoding(false));

        string ps = Path.Combine(Environment.SystemDirectory, @"WindowsPowerShell\v1.0\powershell.exe");
        if (!File.Exists(ps)) ps = "powershell.exe";
        var psi = new ProcessStartInfo(ps, "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File " + LarpCore.Quote(psPath));
        psi.UseShellExecute = false;
        psi.CreateNoWindow = true;
        Process.Start(psi);
        return true;
    }

    static string FileSha256(string path)
    {
        using (var sha = SHA256.Create())
        using (var fs = File.OpenRead(path))
        {
            byte[] hash = sha.ComputeHash(fs);
            var sb = new StringBuilder(64);
            for (int i = 0; i < hash.Length; i++) sb.Append(hash[i].ToString("x2"));
            return sb.ToString();
        }
    }
}

sealed class UpdateProgressForm : Form
{
    readonly ReleaseInfo info;
    readonly string destPath;
    readonly bool en;
    readonly Label statusLabel;
    readonly Panel barBg, barFill;
    readonly Button cancelBtn;
    WebClient client;
    int pct;

    [DllImport("dwmapi.dll")]
    static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int value, int size);

    public UpdateProgressForm(ReleaseInfo info, string destPath, bool en)
    {
        this.info = info;
        this.destPath = destPath;
        this.en = en;

        Text = en ? "Updating Larp Pascal" : "Atualizando Larp Pascal";
        FormBorderStyle = FormBorderStyle.FixedDialog;
        MaximizeBox = false;
        MinimizeBox = false;
        StartPosition = FormStartPosition.CenterParent;
        BackColor = Color.FromArgb(14, 17, 15);
        ForeColor = Color.FromArgb(243, 245, 250);
        ClientSize = new Size(440, 152);

        statusLabel = new Label();
        statusLabel.Text = (en ? "Downloading " : "Baixando ") + info.Tag + "...";
        statusLabel.Font = new Font("Segoe UI Semibold", 10f);
        statusLabel.ForeColor = ForeColor;
        statusLabel.SetBounds(22, 22, 396, 26);
        Controls.Add(statusLabel);

        barBg = new Panel();
        barBg.BackColor = Color.FromArgb(38, 46, 40);
        barBg.SetBounds(22, 60, 396, 12);
        Controls.Add(barBg);

        barFill = new Panel();
        barFill.BackColor = Color.FromArgb(118, 185, 0);
        barFill.SetBounds(0, 0, 0, 12);
        barBg.Controls.Add(barFill);

        cancelBtn = new Button();
        cancelBtn.Text = en ? "Cancel" : "Cancelar";
        cancelBtn.FlatStyle = FlatStyle.Flat;
        cancelBtn.BackColor = Color.FromArgb(26, 31, 27);
        cancelBtn.ForeColor = ForeColor;
        cancelBtn.FlatAppearance.BorderColor = Color.FromArgb(74, 92, 76);
        cancelBtn.SetBounds(326, 98, 92, 32);
        cancelBtn.Click += delegate
        {
            if (client != null) client.CancelAsync();
            DialogResult = DialogResult.Cancel;
        };
        Controls.Add(cancelBtn);
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        int on = 1;
        try { if (DwmSetWindowAttribute(Handle, 20, ref on, 4) != 0) DwmSetWindowAttribute(Handle, 19, ref on, 4); } catch { }
    }

    protected override void OnShown(EventArgs e)
    {
        base.OnShown(e);
        try { ServicePointManager.SecurityProtocol = (SecurityProtocolType)3072; } catch { }
        client = new WebClient();
        client.Headers[HttpRequestHeader.UserAgent] = "Larp-Pascal-Launcher/" + LarpCore.AppVersion;
        client.DownloadProgressChanged += delegate(object s, DownloadProgressChangedEventArgs ev)
        {
            pct = ev.ProgressPercentage;
            barFill.Width = (int)Math.Round(barBg.Width * (pct / 100.0));
            double mbGot = ev.BytesReceived / (1024.0 * 1024.0);
            double mbTot = ev.TotalBytesToReceive / (1024.0 * 1024.0);
            statusLabel.Text = mbTot > 0
                ? string.Format("{0} {1} \u2014 {2:0.0} / {3:0.0} MB ({4}%)", en ? "Downloading" : "Baixando", info.Tag, mbGot, mbTot, pct)
                : string.Format("{0} {1} \u2014 {2:0.0} MB", en ? "Downloading" : "Baixando", info.Tag, mbGot);
        };
        client.DownloadFileCompleted += delegate(object s, System.ComponentModel.AsyncCompletedEventArgs ev)
        {
            if (ev.Cancelled) return;
            if (ev.Error != null)
            {
                MessageBox.Show(this,
                    (en ? "Download failed:\n\n" : "Falha no download:\n\n") + ev.Error.Message,
                    "Larp Pascal", MessageBoxButtons.OK, MessageBoxIcon.Error);
                DialogResult = DialogResult.Cancel;
                return;
            }
            DialogResult = DialogResult.OK;
        };
        client.DownloadFileAsync(new Uri(info.DownloadUrl), destPath);
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing && client != null) { client.Dispose(); client = null; }
        base.Dispose(disposing);
    }
}
