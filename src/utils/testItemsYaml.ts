import { load as loadYaml } from "js-yaml";

interface CommandConf {
  cmd?: string;
  key?: string;
  match?: { mode?: string; patterns?: string[] };
  wait_time?: number;
}

export interface TestItemsImport {
  notebookName: string;
  title: string;
  content: string;
  enabledCount: number;
  skippedCount: number;
}

// 把测试项配置渲染成「判定」说明
function describeJudge(conf: CommandConf): string {
  if (conf.key) return `输出匹配 \`${conf.key}\``;
  const m = conf.match;
  if (!m) return "";
  const mode = (m.mode ?? "").toLowerCase();
  const patterns = m.patterns ?? [];
  if (mode === "none" || patterns.length === 0) return "不校验输出";
  const list = patterns.map((p) => `\`${p}\``).join("、");
  if (mode === "or") return `输出包含 ${list} 中任意一个`;
  if (mode === "exact") return `输出完全等于 ${list}`;
  return `输出同时包含 ${list}`;
}

// 解析测试项 YAML（test_items 开关 + commands 配置），只保留启用的测试项
export function parseTestItemsYaml(
  text: string,
  fileName: string
): TestItemsImport {
  const data = loadYaml(text) as {
    test_items?: Record<string, unknown>;
    commands?: Record<string, CommandConf>;
  } | null;

  if (!data || typeof data !== "object") {
    throw new Error("YAML 内容为空或格式不正确");
  }

  const items = data.test_items ?? {};
  const commands = data.commands ?? {};
  const names = Object.keys(items);
  if (names.length === 0) {
    throw new Error("未找到 test_items 配置");
  }

  const enabled = names.filter((n) => items[n] === true);
  const skippedCount = names.length - enabled.length;

  const base = fileName.replace(/\.ya?ml$/i, "");
  const device = base.replace(/^cmd_/i, "").trim() || "导入的测试项";

  const sections = enabled.map((name) => {
    const conf = commands[name] ?? {};
    const lines: string[] = [`## ${name}`, ""];

    const meta: string[] = [];
    if (typeof conf.wait_time === "number") {
      meta.push(`**等待时间** ${conf.wait_time}s`);
    }
    const judge = describeJudge(conf);
    if (judge) meta.push(`**判定** ${judge}`);
    if (meta.length > 0) lines.push(meta.join(" · "), "");

    if (conf.cmd) {
      lines.push("```bash", conf.cmd, "```", "");
    } else {
      lines.push("_（未配置命令）_", "");
    }
    return lines.join("\n");
  });

  const content = [
    `# ${device} 测试项`,
    "",
    `- 来源文件：${fileName}`,
    `- 启用测试项：${enabled.length} 项（另有 ${skippedCount} 项已跳过，未导入）`,
    "",
    "## 测试硬件照片",
    "",
    "_在此处粘贴硬件照片（把光标放到这一行，按 Ctrl+V）_",
    "",
    "---",
    "",
    sections.join("\n"),
  ].join("\n");

  return {
    notebookName: device,
    title: `${device} 测试项`,
    content,
    enabledCount: enabled.length,
    skippedCount,
  };
}
