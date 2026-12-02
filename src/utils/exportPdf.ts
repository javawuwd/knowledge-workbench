export interface PdfResult {
  /** PDF 的 base64 内容（不含 data: 前缀） */
  base64: string;
  fileName: string;
}

/**
 * 把预览区元素渲染成 A4 的 PDF。
 * 通过临时切换到亮色主题，避免暗色主题下导出成黑底。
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

  const root = document.documentElement;
  const prevTheme = root.dataset.theme;
  root.dataset.theme = "light";

  let canvas: HTMLCanvasElement;
  try {
    canvas = await html2canvas(el, {
      backgroundColor: "#ffffff",
      scale: 2,
      useCORS: true,
      logging: false,
      windowWidth: el.scrollWidth,
      windowHeight: el.scrollHeight,
    });
  } finally {
    if (prevTheme) root.dataset.theme = prevTheme;
    else delete root.dataset.theme;
  }

  const pdf = new jsPDF({ unit: "mm", format: "a4", orientation: "portrait" });
  const pageWidth = pdf.internal.pageSize.getWidth();
  const pageHeight = pdf.internal.pageSize.getHeight();
  const margin = 12;
  const contentWidth = pageWidth - margin * 2;
  const contentHeight = pageHeight - margin * 2;

  // 每页对应源图的高度（像素）
  const pxPerMm = canvas.width / contentWidth;
  const sliceHeight = Math.max(1, Math.floor(contentHeight * pxPerMm));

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
      margin,
      margin,
      contentWidth,
      (h * contentWidth) / canvas.width
    );

    offsetY += h;
    pageIndex += 1;
  }

  const dataUri = pdf.output("datauristring");
  return { base64: dataUri.split(",")[1] ?? "", fileName };
}
