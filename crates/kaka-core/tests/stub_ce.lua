-- A tiny stand-in for the parts of Cheat Engine's Lua API the companion uses.
-- Records follow celua.txt: ID, Description, Type (vtAutoAssembler = 11),
-- Active, Value, Parent, IsGroupHeader, DropDown*, OnActivationFailure.
-- Entry 3 cannot be switched on (like an AA script whose aobscan fails) and
-- has its own failure handler; entry 4 is a one-shot action that switches
-- itself off again, like the attach entries of many tables.
STUB = { loaded = nil, opened = 0, timers = {}, oneshots = {}, save = { FileName = '' } }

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
