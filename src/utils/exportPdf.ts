export interface PdfResult {
  /** PDF 的 base64 内容（不含 data: 前缀） */
  base64: string;
  fileName: string;
}

const PAGE_WIDTH_MM = 210;
const PAGE_HEIGHT_MM = 297;
const MARGIN_MM = 14;

/**
 * 把预览区内容渲染成 A4 的 PDF。
 * 关键点：把内容克隆到固定宽度的离屏容器里（按 A4 版心的 96dpi 像素宽度），
 * 这样字号与打印文档一致，不会被放大。
 * html2canvas / jspdf 按需加载，不拖慢应用启动。
 */
export async function renderElementToPdf(
  el: HTMLElement,
  fileName: string
): Promise<PdfResult> {
  const [{ default: html2canvas }, { jsPDF }] = await Promise.all([
    import("html2canvas"),
    import("jspdf"),
  ]);

  const contentWidthMm = PAGE_WIDTH_MM - MARGIN_MM * 2;
  const contentHeightMm = PAGE_HEIGHT_MM - MARGIN_MM * 2;
  // A4 版心在 96dpi 下的像素宽度（1mm ≈ 3.7795px）
  const contentWidthPx = Math.round((contentWidthMm * 96) / 25.4);

  // 暗色主题下导出会变成黑底，临时切到亮色
  const root = document.documentElement;
  const prevTheme = root.dataset.theme;
  root.dataset.theme = "light";

  // 克隆到离屏容器：固定版心宽度、去掉高度限制
  const holder = document.createElement("div");
  holder.style.cssText = [
    "position:fixed",
    "left:-10000px",
    "top:0",
    `width:${contentWidthPx}px`,
    "background:#ffffff",
    "padding:0",
    "margin:0",
    "z-index:-1",
  ].join(";");

  const clone = el.cloneNode(true) as HTMLElement;
  clone.style.flex = "none";
  clone.style.height = "auto";
  clone.style.maxHeight = "none";
  clone.style.overflow = "visible";
  clone.style.padding = "0";
  clone.style.background = "#ffffff";
  holder.appendChild(clone);
  document.body.appendChild(holder);

  let canvas: HTMLCanvasElement;
  try {
    canvas = await html2canvas(clone, {
      backgroundColor: "#ffffff",
      scale: 2,
      useCORS: true,
      logging: false,
      width: contentWidthPx,
      windowWidth: contentWidthPx,
      scrollX: 0,
      scrollY: 0,
    });
  } finally {
    holder.remove();
    if (prevTheme) root.dataset.theme = prevTheme;
    else delete root.dataset.theme;
  }

  const pdf = new jsPDF({ unit: "mm", format: "a4", orientation: "portrait" });
  // 每页内容区对应的源图像素高度
  const pxPerMm = canvas.width / contentWidthMm;
  const sliceHeight = Math.max(1, Math.floor(contentHeightMm * pxPerMm));

  let offsetY = 0;
  let pageIndex = 0;
  while (offsetY < canvas.height) {
    const h = Math.min(sliceHeight, canvas.height - offsetY);
    const slice = document.createElement("canvas");
    slice.width = canvas.width;
    slice.height = h;
    const ctx = slice.getContext("2d");
    if (!ctx) throw new Error("无法创建画布上下文");
    ctx.fillStyle = "#ffffff";
    ctx.fillRect(0, 0, slice.width, slice.height);
    ctx.drawImage(canvas, 0, offsetY, canvas.width, h, 0, 0, canvas.width, h);

    if (pageIndex > 0) pdf.addPage();
    pdf.addImage(
      slice.toDataURL("image/jpeg", 0.92),
      "JPEG",
      MARGIN_MM,
      MARGIN_MM,
      contentWidthMm,
      (h * contentWidthMm) / canvas.width
    );

    offsetY += h;
    pageIndex += 1;
  }

  const dataUri = pdf.output("datauristring");
  return { base64: dataUri.split(",")[1] ?? "", fileName };
}
