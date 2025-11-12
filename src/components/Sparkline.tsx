import { Sparkline as SparklineType, SparklineOptions } from "../types";

interface SparklineProps {
  data: number[];
  type: SparklineType["sparkline_type"];
  options: SparklineOptions;
  width: number;
  height: number;
}

export default function Sparkline({
  data,
  type,
  options,
  width,
  height,
}: SparklineProps) {
  if (!data || data.length === 0) {
    return null;
  }

  const max = Math.max(...data);
  const min = Math.min(...data);
  const range = max - min;

  const y = (val: number) => height - ((val - min) / range) * height;
  const x = (index: number) => (index / (data.length - 1)) * width;

  const renderLine = () => {
    const path = data.map((val, i) => `${i === 0 ? "M" : "L"} ${x(i)} ${y(val)}`).join(" ");
    return <path d={path} stroke={options.line_color} fill="none" strokeWidth="1" />;
  };

  const renderColumn = () => {
    const barWidth = width / data.length;
    return (
      <g>
        {data.map((val, i) => (
          <rect
            key={i}
            x={i * barWidth}
            y={y(val)}
            width={barWidth}
            height={height - y(val)}
            fill={val < 0 ? options.negative_color || options.line_color : options.line_color}
          />
        ))}
      </g>
    );
  };

  const renderWinLoss = () => {
    const barWidth = width / data.length;
    const mid = height / 2;
    return (
      <g>
        {data.map((val, i) => (
          <rect
            key={i}
            x={i * barWidth}
            y={val > 0 ? mid - height / 4 : mid}
            width={barWidth}
            height={height / 4}
            fill={val > 0 ? options.line_color : options.negative_color || "red"}
          />
        ))}
      </g>
    );
  };

  const renderMarkers = () => {
    if (!options.show_markers) return null;
    const highIndex = data.indexOf(max);
    const lowIndex = data.indexOf(min);

    return (
      <>
        {options.high_point_color && (
          <circle cx={x(highIndex)} cy={y(max)} r="2" fill={options.high_point_color} />
        )}
        {options.low_point_color && (
          <circle cx={x(lowIndex)} cy={y(min)} r="2" fill={options.low_point_color} />
        )}
      </>
    );
  };

  const renderAxis = () => {
    if (!options.axis_color) return null;
    return <line x1="0" y1={y(0)} x2={width} y2={y(0)} stroke={options.axis_color} strokeWidth="1" />;
  };

  return (
    <svg width={width} height={height} style={{ overflow: "visible" }}>
      {type === "Line" && renderLine()}
      {type === "Column" && renderColumn()}
      {type === "WinLoss" && renderWinLoss()}
      {renderMarkers()}
      {renderAxis()}
    </svg>
  );
}
