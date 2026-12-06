-- A tiny stand-in for the parts of Cheat Engine's Lua API the companion uses.
-- Records follow celua.txt: ID, Description, Type (vtAutoAssembler = 11),
-- Active, Value, Parent, IsGroupHeader, DropDown*, OnActivationFailure.
-- Entry 3 cannot be switched on (like an AA script whose aobscan fails) and
-- has its own failure handler; entry 4 is a one-shot action that switches
-- itself off again, like the attach entries of many tables.
STUB = { loaded = nil, opened = 0, timers = {}, oneshots = {}, save = { FileName = '' } }

-- Windows: 100 is the main form, 200 the application window (shown blank
-- under Wine), 300 a window of another process. All have the same title.
STUB.visible = { [100] = true, [200] = true, [300] = true }
STUB.native_calls = {}
local SHOW_WINDOW, IS_WINDOW_VISIBLE = 0x7001, 0x7002
local windows = { 100, 200, 300 }
local owners = { [100] = 42, [200] = 42, [300] = 7 }

function getCheatEngineProcessID()
  return 42
end

function getApplication()
  return { Title = 'Cheat Engine' }
end

-- Like Cheat Engine under Wine: it cannot look up its own exports, and the
-- game's symbols are only there from the second lookup on (they load late).
-- STUB.no_user32: no symbols at all. STUB.code_differs: the game's user32 is
-- not the one mapped in Cheat Engine.
local target_lookups = 0
function getAddressSafe(name, localsymbols)
  if localsymbols or STUB.no_user32 or STUB.opened == 0 then
    return nil
  end
  target_lookups = target_lookups + 1
  if target_lookups < 2 then
    return nil
  end
  return ({ ['user32.ShowWindow'] = SHOW_WINDOW, ['user32.IsWindowVisible'] = IS_WINDOW_VISIBLE })[name]
end

local function code(address, here)
  local bytes = {}
  for i = 1, 64 do
    bytes[i] = (address + i + ((here and STUB.code_differs) and 1 or 0)) % 256
  end
  return bytes
end

function readBytes(address, count, as_table)
  assert(count == 64 and as_table, 'reads 64 bytes as a table')
  return code(address, false)
end

function readBytesLocal(address, count, as_table)
  assert(count == 64 and as_table, 'reads 64 bytes as a table')
  return code(address, true)
end

function executeCodeLocalEx(address, ...)
  local args = { ... }
  STUB.native_calls[#STUB.native_calls + 1] = { address, table.unpack(args) }
  if address == IS_WINDOW_VISIBLE then
    return STUB.visible[args[1]] and 1 or 0
  elseif address == SHOW_WINDOW then
    STUB.visible[args[1]] = args[2] ~= 0
    return 1
  end
  error('unknown native function')
end

function getWindow(hwnd, command)
  if command == 0 then -- GW_HWNDFIRST
    return windows[1]
  end
  assert(command == 2, 'GW_HWNDNEXT')
  for i, w in ipairs(windows) do
    if w == hwnd then
      return windows[i + 1] or 0
    end
  end
  return 0
end

function getWindowCaption(hwnd)
  return 'Cheat Engine'
end

function getWindowProcessID(hwnd)
  return owners[hwnd]
end

local function record(fields)
  local active = false
  local r = {
    DropDownCount = 0,
    DropDownValue = {},
    DropDownDescription = {},
    IsGroupHeader = false,
    Value = '',
  }
  for k, v in pairs(fields) do
    r[k] = v
  end
  return setmetatable(r, {
    __index = function(_, k)
      if k == 'Active' then
        return active
      end
    end,
    __newindex = function(t, k, v)
      if k ~= 'Active' then
        rawset(t, k, v)
      elseif v and rawget(t, 'stuck') then
        local handler = rawget(t, 'OnActivationFailure')
        if handler ~= nil then
          handler(t, 'afAOBNotFound', 'The aobscan failed')
        end
      elseif v and rawget(t, 'oneshot') then
        active = false
      else
        active = v
      end
    end,
  })
end

local list = { Count = 0 }
function list.getMemoryRecordByID(id)
  for i = 0, list.Count - 1 do
    if list[i].ID == id then
      return list[i]
    end
  end
end

local function own_failure_handler()
  STUB.own_handler_called = true
  return false
end

local function fill_user_table()
  local group = record({ ID = 0, Description = 'Player', Type = 14, IsGroupHeader = true })
  local ammo = record({ ID = 1, Description = 'Infinite\tammo', Type = 11, Value = '<script>', Parent = group })
  local gold = record({ ID = 2, Description = 'Gold', Type = 2, Value = '100', Parent = group })
  gold.DropDownCount = 2
  gold.DropDownValue = { [0] = '0', [1] = '9999' }
  gold.DropDownDescription = { [0] = 'None', [1] = 'Rich' }
  local stuck = record({ ID = 3, Description = 'Broken', Type = 11, stuck = true })
  stuck.OnActivationFailure = own_failure_handler
  local attach = record({ ID = 4, Description = 'Attach', Type = 11, oneshot = true })
  list[0], list[1], list[2], list[3], list[4] = group, ammo, gold, stuck, attach
  list.Count = 5
  STUB.own_failure_handler = own_failure_handler
end

function getAddressList()
  return list
end

function getProcessIDFromProcessName(name)
  if name == 'Game-Win64-Shipping.exe' then
    return 4242
  end
  return nil
end

function openProcess(pid)
  STUB.opened = pid
end

function getOpenedProcessID()
  return STUB.opened
end

function loadTable(path, merge)
  assert(merge == false and STUB.opened ~= 0, 'attach must happen before loadTable')
  STUB.loaded = path
  fill_user_table()
end

function getMainForm()
  return {
    Handle = 100,
    findComponentByName = function(name)
      if name == 'SaveDialog1' then
        return STUB.save
      end
    end,
  }
end

function createTimer(a, b)
  if type(a) == 'number' then
    STUB.oneshots[#STUB.oneshots + 1] = b
    return nil
  end
  local t = { Interval = 1000 }
  STUB.timers[#STUB.timers + 1] = t
  return t
end

-- Fires the one-shot timers, then every repeating timer `n` times.
function STUB.run(n)
  for _, f in ipairs(STUB.oneshots) do
    f()
  end
  STUB.oneshots = {}
  for _ = 1, n do
    for _, t in ipairs(STUB.timers) do
      t.OnTimer(t)
    end
  end
end
