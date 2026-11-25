=== FUN_1400a2890 1400a2890

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a2890(longlong param_1)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  int iVar4;
  int iVar5;
  int iVar6;
  int iVar7;
  ulonglong uVar8;
  int iVar9;
  double dVar10;
  undefined1 auStack_88 [32];
  undefined8 local_68;
  undefined8 local_60;
  ulonglong local_58;
  int local_50;
  int local_4c;
  int local_48;
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  if (*(char *)(param_1 + 0x40) == '\0') {
    iVar2 = *(int *)(param_1 + 0x24);
    iVar4 = *(int *)(param_1 + 0x30);
    iVar5 = *(int *)(param_1 + 0x2c);
    iVar9 = *(int *)(param_1 + 0x20);
    if (iVar2 < 1) {
      iVar9 = *(int *)(param_1 + 0x20) + iVar2;
    }
    iVar6 = -iVar2;
    if (-iVar2 < 0) {
      iVar6 = iVar2;
    }
    if (iVar5 < 0) {
      iVar4 = (0x10 - iVar4) - *(int *)(param_1 + 0x28);
    }
    iVar2 = -iVar5;
    if (-iVar5 < 0) {
      iVar2 = iVar5;
    }
    FUN_1400a2c80(param_1);
    *(undefined1 *)(param_1 + 0x40) = 1;
    if (*(longlong *)(param_1 + 0x48) != *(longlong *)(param_1 + 0x50)) {
      *(longlong *)(param_1 + 0x50) = *(longlong *)(param_1 + 0x48);
    }
    lua_createtable(*(undefined8 *)(param_1 + 0x38),0,0);
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"g_Elements");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),(longlong)iVar6);
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"length");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),(longlong)*(int *)(param_1 + 0x28));
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"width");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),(longlong)iVar2);
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"xMove");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),(longlong)iVar4);
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"xOffset");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),*(undefined1 *)(param_1 + 0x34));
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"symmetryH");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),*(undefined1 *)(param_1 + 0x35));
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"symmetryV");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),*(uint *)(param_1 + 0x2c) >> 0x1f);
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"flipH");
    lua_pushinteger(*(undefined8 *)(param_1 + 0x38),*(uint *)(param_1 + 0x24) >> 0x1f);
    lua_setglobal(*(undefined8 *)(param_1 + 0x38),"flipV");
    lua_getglobal(*(undefined8 *)(param_1 + 0x38),&DAT_14034d8dc);
    local_60 = 0;
    local_68 = 0;
    iVar2 = lua_pcallk(*(undefined8 *)(param_1 + 0x38),0,0,0);
    uVar3 = lua_gettop(*(undefined8 *)(param_1 + 0x38));
    lua_settop(*(undefined8 *)(param_1 + 0x38),~uVar3);
    if (iVar2 == 0) {
      lua_getglobal(*(undefined8 *)(param_1 + 0x38),"g_Elements");
      local_58 = lua_rawlen(*(undefined8 *)(param_1 + 0x38),0xffffffff);
      iVar2 = -1;
      if (local_58 != 0) {
        iVar4 = 1;
        do {
          uVar8 = (ulonglong)iVar4;
          lua_rawgeti(*(undefined8 *)(param_1 + 0x38),0xffffffff,uVar8);
          lua_getfield(*(undefined8 *)(param_1 + 0x38),0xffffffff,"width");
          dVar10 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x38),0xffffffff,0);
          iVar7 = (int)dVar10;
          lua_settop(*(undefined8 *)(param_1 + 0x38),0xfffffffe);
          lua_getfield(*(undefined8 *)(param_1 + 0x38),0xffffffff,&DAT_14034d9e0);
          dVar10 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x38),0xffffffff,0);
          iVar5 = (int)dVar10;
          lua_settop(*(undefined8 *)(param_1 + 0x38),0xfffffffe);
          lua_getfield(*(undefined8 *)(param_1 + 0x38),0xffffffff,&DAT_14034d9e4);
          dVar10 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x38),0xffffffff,0);
          iVar6 = (int)(dVar10 + (double)iVar9);
          local_48 = iVar6;
          lua_settop(*(undefined8 *)(param_1 + 0x38),0xfffffffe);
          if (iVar5 < 0) {
            iVar5 = 0;
          }
          else if (0xf < iVar5) {
            iVar5 = 0xf;
          }
          if (iVar7 < 1) {
            local_4c = 1;
          }
          else {
            local_4c = iVar7;
            if (0x10 - iVar5 < iVar7) {
              local_4c = 0x10 - iVar5;
            }
          }
          local_50 = iVar5;
          if (iVar2 < iVar6) {
            piVar1 = *(int **)(param_1 + 0x50);
            if (piVar1 == *(int **)(param_1 + 0x58)) {
              FUN_14003ec40(param_1 + 0x48,piVar1,&local_50);
              iVar2 = local_48;
            }
            else {
              *piVar1 = iVar5;
              piVar1[1] = local_4c;
              piVar1[2] = iVar6;
              *(longlong *)(param_1 + 0x50) = *(longlong *)(param_1 + 0x50) + 0xc;
              iVar2 = iVar6;
            }
          }
          lua_settop(*(undefined8 *)(param_1 + 0x38),0xfffffffe);
          iVar4 = iVar4 + 1;
        } while (uVar8 < local_58);
      }
    }
  }
  return;
}


=== FUN_1400a2e30 1400a2e30

int * FUN_1400a2e30(longlong param_1,int *param_2,int *param_3)

{
  int iVar1;
  double dVar2;
  
  iVar1 = (*(int *)(param_1 + 0x30) + *(int *)(param_1 + 0x2c)) * (param_3[2] - *param_3);
  iVar1 = *param_3 + -5 + ((int)(iVar1 + (iVar1 >> 0x1f & 0xfU)) >> 4);
  dVar2 = (double)((*(int *)(param_1 + 0x24) - param_3[0xc]) + *(int *)(param_1 + 0x20)) /
          (double)param_3[0xe];
  dVar2 = (double)FUN_1402a8ee4((double)param_3[3] * (DAT_140398678 - dVar2) +
                                (double)param_3[1] * dVar2);
  *param_2 = iVar1;
  param_2[2] = iVar1 + 10;
  param_2[1] = (int)dVar2 + -5;
  param_2[3] = (int)dVar2 + 5;
  return param_2;
}


=== FUN_1400a2ee0 1400a2ee0

longlong * FUN_1400a2ee0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  int iVar5;
  longlong lVar6;
  longlong *plVar7;
  bool bVar8;
  
  lVar4 = *(longlong *)(param_1 + 0x18);
  lVar6 = 0;
  plVar7 = (longlong *)0x0;
  if (lVar4 != 0) {
    iVar5 = *(int *)(lVar4 + 8);
    do {
      if (iVar5 == 0) goto LAB_1400a2f1e;
      LOCK();
      iVar3 = *(int *)(lVar4 + 8);
      bVar8 = iVar5 == iVar3;
      if (bVar8) {
        *(int *)(lVar4 + 8) = iVar5 + 1;
      }
      else {
        iVar5 = iVar3;
      }
      UNLOCK();
    } while (!bVar8);
    lVar6 = *(longlong *)(param_1 + 0x10);
    plVar7 = *(longlong **)(param_1 + 0x18);
  }
  if (lVar6 != 0) {
    *param_2 = lVar6;
    param_2[1] = (longlong)plVar7;
    return param_2;
  }
LAB_1400a2f1e:
  *param_2 = 0;
  param_2[1] = 0;
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar7 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar5 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return param_2;
}


