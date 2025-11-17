import { Menu, Button, Text } from '@mantine/core';

interface MenuBarProps {
  onNewSheet: () => void;
  onOpen: () => void;
  onSave: () => void;
  onExport: () => void;
  onPrint: () => void;
  onUndo: () => void;
  onRedo: () => void;
  onFind: () => void;
  onReplace: () => void;
  onNameManager: () => void;
  onChartDialog: () => void;
  onSheetProtection: () => void;
  onFormatCells: () => void;
  onSort: () => void;
  onFilter: () => void;
}

export default function MenuBar(props: MenuBarProps) {
  return (
    <div style={{ display: 'flex' }}>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>File</Button>
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item onClick={props.onNewSheet} rightSection={<Text size="xs" c="dimmed">Shift+N</Text>}>New Sheet</Menu.Item>
          <Menu.Item onClick={props.onOpen} rightSection={<Text size="xs" c="dimmed">Ctrl+O</Text>}>Open...</Menu.Item>
          <Menu.Item onClick={props.onSave} rightSection={<Text size="xs" c="dimmed">Ctrl+S</Text>}>Save</Menu.Item>
          <Menu.Item onClick={props.onExport}>Export...</Menu.Item>
          <Menu.Item onClick={props.onPrint} rightSection={<Text size="xs" c="dimmed">Ctrl+P</Text>}>Print / PDF</Menu.Item>
        </Menu.Dropdown>
      </Menu>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>Edit</Button>
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item onClick={props.onUndo} rightSection={<Text size="xs" c="dimmed">Ctrl+Z</Text>}>Undo</Menu.Item>
          <Menu.Item onClick={props.onRedo} rightSection={<Text size="xs" c="dimmed">Ctrl+Y</Text>}>Redo</Menu.Item>
          <Menu.Divider />
          <Menu.Item onClick={props.onFind} rightSection={<Text size="xs" c="dimmed">Ctrl+F</Text>}>Find</Menu.Item>
          <Menu.Item onClick={props.onReplace} rightSection={<Text size="xs" c="dimmed">Ctrl+H</Text>}>Replace</Menu.Item>
          <Menu.Divider />
          <Menu.Item onClick={props.onNameManager}>Name Manager</Menu.Item>
          <Menu.Item onClick={props.onSheetProtection}>Sheet Protection</Menu.Item>
        </Menu.Dropdown>
      </Menu>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>Insert</Button>
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item onClick={props.onChartDialog}>Chart</Menu.Item>
          <Menu.Item onClick={props.onNewSheet}>New Sheet</Menu.Item>
        </Menu.Dropdown>
      </Menu>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>View</Button>
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item onClick={props.onPrint}>Print Preview</Menu.Item>
        </Menu.Dropdown>
      </Menu>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>Format</Button>
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item onClick={props.onFormatCells}>Format Cells</Menu.Item>
        </Menu.Dropdown>
      </Menu>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>Data</Button>
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item onClick={props.onSort}>Sort</Menu.Item>
          <Menu.Item onClick={props.onFilter}>Filter</Menu.Item>
        </Menu.Dropdown>
      </Menu>
      <Menu shadow="md" width={200}>
        <Menu.Target>
          <Button>Help</Button>
        </Menu.Target>
        <Menu.Dropdown>
          <Menu.Item onClick={() => window.open("https://docs.google.com/spreadsheets/d/1_s_QT25JXy_wy-b-4_f-I_f-s_V-f-s_V-f-s_V-f-s_V/edit?usp=sharing", "_blank")}>Docs</Menu.Item>
          <Menu.Item onClick={() => alert("Spreadsheet App v1.0")}>About</Menu.Item>
        </Menu.Dropdown>
      </Menu>
    </div>
  );
}
