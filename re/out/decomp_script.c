=== g_Elements @ FUN_14003d7f0 14003d7f0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14003d7f0(longlong param_1)

{
  int *piVar1;
  double dVar2;
  char cVar3;
  int iVar4;
  uint uVar5;
  undefined8 uVar6;
  undefined8 *puVar7;
  ulonglong uVar8;
  longlong *plVar9;
  longlong lVar10;
  undefined8 *puVar11;
  undefined8 ****ppppuVar12;
  int iVar13;
  wchar_t *pwVar14;
  longlong lVar15;
  int iVar16;
  int iVar17;
  undefined8 *puVar18;
  longlong lVar19;
  undefined4 uVar20;
  undefined1 auStack_178 [32];
  undefined8 local_158;
  undefined8 local_150;
  int local_148;
  ulonglong local_140;
  undefined8 local_138;
  undefined8 uStack_130;
  undefined8 local_128;
  undefined8 local_120;
  undefined8 local_118;
  undefined8 uStack_110;
  undefined8 local_108;
  undefined8 uStack_100;
  undefined8 local_f8;
  longlong lStack_f0;
  longlong local_e8;
  ulonglong uStack_e0;
  undefined8 ****local_d8 [2];
  undefined8 local_c8;
  ulonglong local_c0;
  undefined8 local_b8;
  undefined8 uStack_b0;
  undefined8 local_a8;
  undefined8 local_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 uStack_60;
  undefined8 *local_58;
  undefined8 *puStack_50;
  undefined8 local_48;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_178;
  iVar16 = 0;
  if (*(longlong *)(param_1 + 0x1e8) != 0) {
    if (*(longlong *)(param_1 + 0x768) != *(longlong *)(param_1 + 0x770)) {
      *(longlong *)(param_1 + 0x770) = *(longlong *)(param_1 + 0x768);
    }
    lVar19 = -1;
    if (*(longlong *)(param_1 + 0x708) == 0) {
      uVar6 = luaL_newstate();
      *(undefined8 *)(param_1 + 0x708) = uVar6;
      luaL_openlibs(uVar6);
      uVar20 = FUN_140020570(&DAT_1404068f8,&local_f8,param_1 + 0x710);
      if (*(char *)(local_e8 + 0x19) != '\0') goto LAB_14003def1;
      lVar10 = local_e8;
      cVar3 = FUN_140020710(uVar20,param_1 + 0x710,local_e8 + 0x20);
      if (cVar3 != '\0') goto LAB_14003def1;
      FUN_1400034a0(&local_b8,lVar10 + 0x60);
      FUN_1400034a0(local_d8,&local_b8);
      puVar7 = (undefined8 *)FUN_140003a10(&local_138,local_d8);
      if (0xf < (ulonglong)puVar7[3]) {
        puVar7 = (undefined8 *)*puVar7;
      }
      iVar4 = luaL_loadfilex(*(undefined8 *)(param_1 + 0x708),puVar7,0);
      if (iVar4 == 0) {
        local_150 = 0;
        local_158 = 0;
        lua_pcallk(*(undefined8 *)(param_1 + 0x708),0,0xffffffff,0);
      }
      FUN_140003430(&local_138);
      FUN_140002a40(&local_b8);
    }
    lua_createtable(*(undefined8 *)(param_1 + 0x708),0,0);
    lua_setglobal(*(undefined8 *)(param_1 + 0x708),"g_Elements");
    local_98 = 0;
    uStack_90 = 0;
    local_88 = 0;
    uStack_80 = 0;
    local_78 = 0;
    uStack_70 = 0;
    local_68 = 0;
    uStack_60 = 0;
    local_58 = (undefined8 *)0x0;
    puStack_50 = (undefined8 *)0x0;
    local_48 = 0;
    uVar20 = FUN_140020570(&DAT_1404068f8,&local_f8,param_1 + 0x710);
    lVar10 = local_e8;
    if ((*(char *)(local_e8 + 0x19) != '\0') ||
       (cVar3 = FUN_140020710(uVar20,param_1 + 0x710,local_e8 + 0x20), cVar3 != '\0')) {
LAB_14003def1:
                    /* WARNING: Subroutine does not return */
      FUN_1400f0d5c("invalid map<K, T> key");
    }
    FUN_1400034a0(&local_98,lVar10 + 0x40);
    FUN_1400034a0(&local_78,lVar10 + 0x60);
    local_58 = (undefined8 *)0x0;
    puStack_50 = (undefined8 *)0x0;
    local_48 = 0;
    FUN_14003e580(&local_58,(*(longlong *)(lVar10 + 0x88) - *(longlong *)(lVar10 + 0x80)) / 0x50);
    puVar7 = puStack_50;
    if (local_58 != puStack_50) {
      puVar18 = local_58 + 1;
      do {
        iVar4 = *(int *)(puVar18 + -1);
        if (((iVar4 == 0) || (iVar4 == 2)) || (iVar4 == 3)) {
          uVar8 = FUN_140002ef0(local_d8,puVar18);
          local_140 = uVar8;
          plVar9 = (longlong *)FUN_140095390(param_1 + 0x518,&local_f8,uVar8);
          iVar4 = (**(code **)(**(longlong **)(*plVar9 + 0x40) + 0x10))();
          FUN_140003430(uVar8);
          lua_pushinteger(*(undefined8 *)(param_1 + 0x708),(longlong)iVar4);
          puVar11 = puVar18;
          if (0xf < (ulonglong)puVar18[3]) {
            puVar11 = (undefined8 *)*puVar18;
          }
          lua_setglobal(*(undefined8 *)(param_1 + 0x708),puVar11);
        }
        puVar11 = puVar18 + 9;
        puVar18 = puVar18 + 10;
      } while (puVar11 != puVar7);
    }
    lua_getglobal(*(undefined8 *)(param_1 + 0x708),&DAT_14034d8dc);
    local_150 = 0;
    local_158 = 0;
    iVar4 = lua_pcallk(*(undefined8 *)(param_1 + 0x708),0,0,0);
    if (iVar4 == 0) {
      uVar5 = lua_gettop(*(undefined8 *)(param_1 + 0x708));
      lua_settop(*(undefined8 *)(param_1 + 0x708),~uVar5);
      lua_getglobal(*(undefined8 *)(param_1 + 0x708),"g_Elements");
      local_140 = lua_rawlen(*(undefined8 *)(param_1 + 0x708),0xffffffff);
      local_148 = -1;
      if (local_140 != 0) {
        do {
          lua_rawgeti(*(undefined8 *)(param_1 + 0x708),0xffffffff,(longlong)(iVar16 + 1));
          lua_getfield(*(undefined8 *)(param_1 + 0x708),0xffffffff,"width");
          dVar2 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
          iVar4 = (int)dVar2;
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          lua_getfield(*(undefined8 *)(param_1 + 0x708),0xffffffff,&DAT_14034d9e0);
          dVar2 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
          iVar13 = (int)dVar2;
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          lua_getfield(*(undefined8 *)(param_1 + 0x708),0xffffffff,&DAT_14034d9e4);
          dVar2 = (double)lua_tonumberx(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
          iVar17 = (int)dVar2;
          lStack_f0 = CONCAT44(lStack_f0._4_4_,iVar17);
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          if (iVar13 < 0) {
            iVar13 = 0;
          }
          else if (0xf < iVar13) {
            iVar13 = 0xf;
          }
          if (iVar4 < 1) {
            iVar4 = 1;
          }
          else if (0x10 - iVar13 < iVar4) {
            iVar4 = 0x10 - iVar13;
          }
          local_f8 = (undefined8 *)CONCAT44(iVar4,iVar13);
          if (local_148 < iVar17) {
            piVar1 = *(int **)(param_1 + 0x770);
            if (piVar1 == *(int **)(param_1 + 0x778)) {
              FUN_14003ec40(param_1 + 0x768,piVar1,&local_f8);
              local_148 = (int)lStack_f0;
            }
            else {
              *piVar1 = iVar13;
              piVar1[1] = iVar4;
              piVar1[2] = iVar17;
              *(longlong *)(param_1 + 0x770) = *(longlong *)(param_1 + 0x770) + 0xc;
              local_148 = iVar17;
            }
          }
          lua_settop(*(undefined8 *)(param_1 + 0x708),0xfffffffe);
          iVar16 = iVar16 + 1;
        } while ((ulonglong)(longlong)iVar16 < local_140);
      }
      FUN_14003d230(param_1 + 0x1a8,param_1 + 0x768);
      InvalidateRect(*(HWND *)(param_1 + 0x1e8),(RECT *)0x0,0);
    }
    else {
      pwVar14 = L"";
      switch(iVar4) {
      case 1:
        pwVar14 = L"Can not use yield.";
        break;
      case 2:
        pwVar14 = L"Runtime error.";
        break;
      case 3:
        pwVar14 = L"Syntax error.";
        break;
      case 4:
        pwVar14 = L"Memory allocation error.";
        break;
      case 5:
        pwVar14 = L"Message handler error.";
        break;
      case 6:
        pwVar14 = L"File io error.";
      }
      lVar10 = lua_tolstring(*(undefined8 *)(param_1 + 0x708),0xffffffff,0);
      local_138 = 0;
      uStack_130 = 0;
      local_128 = 0;
      local_120 = 0;
      lVar15 = -1;
      do {
        lVar15 = lVar15 + 1;
      } while (*(char *)(lVar10 + lVar15) != '\0');
      FUN_140003d30(&local_138,lVar10);
      FUN_1400037b0(local_d8,&local_138);
      local_b8 = 0;
      uStack_b0 = 0;
      local_a8 = 0;
      local_a0 = 0;
      do {
        lVar19 = lVar19 + 1;
      } while (pwVar14[lVar19] != L'\0');
      FUN_140003b50(&local_b8,pwVar14,lVar19);
      puVar7 = (undefined8 *)FUN_140008910(&local_b8,&DAT_1403484c8,2);
      local_118 = *puVar7;
      uStack_110 = puVar7[1];
      local_108 = puVar7[2];
      uStack_100 = puVar7[3];
      puVar7[2] = 0;
      puVar7[3] = 7;
      *(undefined2 *)puVar7 = 0;
      ppppuVar12 = local_d8;
      if (7 < local_c0) {
        ppppuVar12 = local_d8[0];
      }
      plVar9 = (longlong *)FUN_140008910(&local_118,ppppuVar12,local_c8);
      local_f8 = (undefined8 *)*plVar9;
      lStack_f0 = plVar9[1];
      local_e8 = plVar9[2];
      uStack_e0 = plVar9[3];
      plVar9[2] = 0;
      plVar9[3] = 7;
      *(undefined2 *)plVar9 = 0;
      puVar7 = &local_f8;
      if (7 < uStack_e0) {
        puVar7 = local_f8;
      }
      FUN_140100198(puVar7,0x10,0);
      FUN_140002a40(&local_f8);
      FUN_140002a40(&local_118);
      FUN_140002a40(&local_b8);
      uVar5 = lua_gettop(*(undefined8 *)(param_1 + 0x708));
      lua_settop(*(undefined8 *)(param_1 + 0x708),~uVar5);
      FUN_140002a40(local_d8);
    }
    FUN_14003e4c0(&local_58);
    FUN_140002a40(&local_78);
    FUN_140002a40(&local_98);
  }
  return;
}


=== g_Elements @ FUN_1400a2890 1400a2890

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


=== !mgscr-begin @ FUN_140095ed0 140095ed0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Removing unreachable block (ram,0x00014009619e) */
/* WARNING: Removing unreachable block (ram,0x0001400961e0) */

undefined8 FUN_140095ed0(undefined8 param_1,longlong param_2)

{
  bool bVar1;
  undefined1 uVar2;
  int iVar3;
  undefined4 uVar4;
  longlong *plVar5;
  undefined8 *puVar6;
  char *******pppppppcVar7;
  undefined8 uVar8;
  undefined4 *puVar9;
  undefined8 *******pppppppuVar10;
  undefined8 *_Buf1;
  undefined8 *puVar11;
  ulonglong uVar12;
  uint uVar13;
  uint uVar14;
  undefined8 *puVar15;
  longlong lVar16;
  bool bVar17;
  undefined4 extraout_XMM0_Da;
  undefined4 uVar18;
  undefined1 auStack_2f8 [48];
  uint local_2c8;
  undefined8 *******local_2c0;
  undefined8 uStack_2b8;
  longlong local_2b0;
  ulonglong local_2a8;
  undefined4 *local_2a0;
  undefined1 local_298 [32];
  undefined1 local_278 [8];
  longlong *local_270;
  undefined4 local_268 [2];
  longlong local_260;
  undefined8 uStack_258;
  undefined8 local_250;
  undefined8 local_248;
  longlong local_240;
  longlong lStack_238;
  longlong local_230;
  ulonglong uStack_228;
  undefined4 *local_220;
  undefined4 local_218 [2];
  longlong local_210;
  undefined8 uStack_208;
  undefined8 local_200;
  undefined8 local_1f8;
  longlong local_1f0;
  longlong lStack_1e8;
  longlong local_1e0;
  ulonglong uStack_1d8;
  undefined8 local_1d0;
  undefined4 local_1c8 [2];
  longlong local_1c0;
  undefined8 uStack_1b8;
  undefined8 local_1b0;
  undefined8 local_1a8;
  longlong local_1a0;
  longlong lStack_198;
  longlong local_190;
  ulonglong uStack_188;
  undefined8 local_180;
  longlong local_178 [2];
  byte local_168 [48];
  longlong alStack_138 [14];
  undefined **local_c8 [12];
  undefined8 *local_68;
  undefined8 *puStack_60;
  longlong local_58;
  char *******local_50;
  undefined8 uStack_48;
  ulonglong local_40;
  ulonglong local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_2f8;
  uVar14 = 0;
  local_2c8 = 0;
  FUN_1402d2e00(local_178,0,0x110);
  plVar5 = (longlong *)(param_2 + 0x20);
  if (7 < *(ulonglong *)(param_2 + 0x38)) {
    plVar5 = (longlong *)*plVar5;
  }
  FUN_140098690(local_178,plVar5,1);
  *(undefined ***)((longlong)local_178 + (longlong)*(int *)(local_178[0] + 4)) =
       std::basic_ifstream<char,std::char_traits<char>_>::vftable;
  *(int *)((longlong)local_178 + (longlong)*(int *)(local_178[0] + 4) + -4) =
       *(int *)(local_178[0] + 4) + -0xb0;
  if ((local_168[*(int *)(local_178[0] + 4)] & 6) != 0) {
    uVar8 = 0;
LAB_140096a79:
    *(undefined ***)((longlong)local_178 + (longlong)*(int *)(local_178[0] + 4)) =
         std::basic_ifstream<char,std::char_traits<char>_>::vftable;
    *(int *)((longlong)local_178 + (longlong)*(int *)(local_178[0] + 4) + -4) =
         *(int *)(local_178[0] + 4) + -0xb0;
    FUN_140097880(local_168);
    *(undefined ***)((longlong)local_178 + (longlong)*(int *)(local_178[0] + 4)) =
         std::basic_istream<char,std::char_traits<char>_>::vftable;
    *(int *)((longlong)local_178 + (longlong)*(int *)(local_178[0] + 4) + -4) =
         *(int *)(local_178[0] + 4) + -0x18;
    local_c8[0] = std::ios_base::vftable;
    std::ios_base::_Ios_base_dtor((ios_base *)local_c8);
    return uVar8;
  }
  uStack_48 = 0;
  local_40 = 0;
  local_38 = 0xf;
  local_50 = (char *******)0x0;
  local_68 = (undefined8 *)0x0;
  puStack_60 = (undefined8 *)0x0;
  local_58 = 0;
LAB_140095fcb:
  bVar1 = false;
LAB_140095fd0:
  do {
    do {
      do {
        uVar13 = uVar14;
        local_270 = *(longlong **)
                     (*(longlong *)((longlong)alStack_138 + (longlong)*(int *)(local_178[0] + 4)) +
                     8);
        (**(code **)(*local_270 + 8))();
        plVar5 = (longlong *)FUN_140039310(local_278);
        uVar2 = (**(code **)(*plVar5 + 0x40))(plVar5,10);
        if ((local_270 != (longlong *)0x0) &&
           (puVar6 = (undefined8 *)(**(code **)(*local_270 + 0x10))(), puVar6 != (undefined8 *)0x0))
        {
          (**(code **)*puVar6)(puVar6,1);
        }
        plVar5 = (longlong *)FUN_140098a40(local_178,&local_50,uVar2);
        puVar6 = puStack_60;
        if ((*(byte *)((longlong)*(int *)(*plVar5 + 4) + 0x10 + (longlong)plVar5) & 6) != 0) {
          uVar8 = 1;
          uVar18 = extraout_XMM0_Da;
          puVar15 = local_68;
          if (local_68 != (undefined8 *)0x0) {
            for (; puVar15 != puVar6; puVar15 = puVar15 + 4) {
              uVar18 = FUN_140003430(puVar15);
            }
            uVar12 = local_58 - (longlong)local_68 & 0xffffffffffffffe0;
            puVar6 = local_68;
            if (0xfff < uVar12) {
              puVar6 = (undefined8 *)local_68[-1];
              if (0x1f < (ulonglong)((longlong)local_68 + (-8 - (longlong)puVar6))) {
                    /* WARNING: Subroutine does not return */
                FUN_1402a2d34(uVar18,uVar12 + 0x27);
              }
            }
            FUN_140004c40(puVar6);
            local_68 = (undefined8 *)0x0;
            puStack_60 = (undefined8 *)0x0;
            local_58 = 0;
          }
          FUN_140003430(&local_50);
          goto LAB_140096a79;
        }
        uVar14 = uVar13;
      } while (local_40 < 2);
      pppppppcVar7 = (char *******)&local_50;
      if (0xf < local_38) {
        pppppppcVar7 = local_50;
      }
    } while (*(char *)pppppppcVar7 != '-');
    pppppppcVar7 = (char *******)&local_50;
    if (0xf < local_38) {
      pppppppcVar7 = local_50;
    }
  } while (*(char *)((longlong)pppppppcVar7 + 1) != '-');
  local_2c0 = (undefined8 *******)0x0;
  uStack_2b8 = 0;
  local_2b0 = 0;
  local_2a8 = 0;
  lVar16 = -1;
  if (local_40 - 2 != -1) {
    lVar16 = local_40 - 2;
  }
  pppppppcVar7 = (char *******)&local_50;
  if (0xf < local_38) {
    pppppppcVar7 = local_50;
  }
  FUN_140003d30(&local_2c0,(char *)((longlong)pppppppcVar7 + 2),lVar16);
  pppppppuVar10 = &local_2c0;
  if (0xf < local_2a8) {
    pppppppuVar10 = local_2c0;
  }
  if (local_2b0 == 0xc) {
    iVar3 = memcmp(pppppppuVar10,"!mgscr-begin",0xc);
    FUN_140003430(&local_2c0);
    if (iVar3 == 0) {
      bVar1 = true;
      uVar14 = uVar13 | 1;
      goto LAB_140095fd0;
    }
  }
  else {
    FUN_140003430(&local_2c0);
  }
  local_2c0 = (undefined8 *******)0x0;
  uStack_2b8 = 0;
  local_2b0 = 0;
  local_2a8 = 0;
  if (local_40 < 2) {
LAB_140096b42:
    local_2a8 = 0;
    local_2b0 = 0;
    uStack_2b8 = 0;
    local_2c0 = (undefined8 *******)0x0;
                    /* WARNING: Subroutine does not return */
    FUN_140008620();
  }
  lVar16 = -1;
  if (local_40 - 2 != -1) {
    lVar16 = local_40 - 2;
  }
  pppppppcVar7 = (char *******)&local_50;
  if (0xf < local_38) {
    pppppppcVar7 = local_50;
  }
  FUN_140003d30(&local_2c0,(char *)((longlong)pppppppcVar7 + 2),lVar16);
  uVar14 = uVar13 | 3;
  pppppppuVar10 = &local_2c0;
  if (0xf < local_2a8) {
    pppppppuVar10 = local_2c0;
  }
  if (local_2b0 == 10) {
    iVar3 = memcmp(pppppppuVar10,"!mgscr-end",10);
    FUN_140003430(&local_2c0);
    if (iVar3 == 0) goto LAB_140095fcb;
  }
  else {
    FUN_140003430(&local_2c0);
  }
  if (bVar1) {
    local_2c0 = (undefined8 *******)0x0;
    uStack_2b8 = 0;
    local_2b0 = 0;
    local_2a8 = 0;
    if (local_40 < 2) goto LAB_140096b42;
    lVar16 = -1;
    if (local_40 - 2 != -1) {
      lVar16 = local_40 - 2;
    }
    pppppppcVar7 = (char *******)&local_50;
    if (0xf < local_38) {
      pppppppcVar7 = local_50;
    }
    FUN_140003d30(&local_2c0,(char *)((longlong)pppppppcVar7 + 2),lVar16);
    local_2c8 = uVar13 | 7;
    FUN_140097d20(&local_68,&local_2c0);
    FUN_140003430(&local_2c0);
    puVar15 = local_68;
    lVar16 = local_68[2];
    uVar12 = local_68[3];
    puVar6 = local_68;
    if (0xf < uVar12) {
      puVar6 = (undefined8 *)*local_68;
    }
    if ((lVar16 == 5) && (iVar3 = memcmp(puVar6,"title",5), iVar3 == 0)) {
      if (1 < (ulonglong)((longlong)puStack_60 - (longlong)puVar15 >> 5)) {
        uVar8 = FUN_140002ef0(&local_2c0,puVar15 + 4);
        uVar8 = FUN_1400037b0(local_298,uVar8);
        FUN_140003010(param_2,uVar8);
        FUN_140002a40(local_298);
        uVar14 = local_2c8;
        goto LAB_140095fd0;
      }
    }
    else {
      puVar6 = puVar15;
      if (0xf < uVar12) {
        puVar6 = (undefined8 *)*puVar15;
      }
      if (((lVar16 == 8) && (iVar3 = memcmp(puVar6,"variable",8), puVar6 = puStack_60, iVar3 == 0))
         && (1 < (ulonglong)((longlong)puStack_60 - (longlong)puVar15 >> 5))) {
        puVar11 = puVar15 + 4;
        lVar16 = puVar15[6];
        uVar12 = puVar15[7];
        _Buf1 = puVar11;
        if (0xf < uVar12) {
          _Buf1 = (undefined8 *)*puVar11;
        }
        if ((lVar16 == 5) && (iVar3 = memcmp(_Buf1,"track",5), iVar3 == 0)) {
LAB_1400963d7:
          if (6 < (ulonglong)((longlong)puVar6 - (longlong)puVar15 >> 5)) {
            uStack_258 = 0;
            local_250 = 0;
            local_248 = 0xf;
            local_260 = 0;
            lStack_238 = 0;
            local_230 = 0;
            uStack_228 = 7;
            local_240 = 0;
            local_220 = (undefined4 *)0x0;
            local_268[0] = 0;
            plVar5 = puVar15 + 8;
            if (&local_260 != plVar5) {
              if (0xf < (ulonglong)puVar15[0xb]) {
                plVar5 = (longlong *)*plVar5;
              }
              FUN_140033ce0(&local_260,plVar5,puVar15[10]);
              puVar15 = local_68;
            }
            uVar12 = uStack_228;
            uVar18 = local_268[0];
            uVar8 = FUN_140002ef0(local_298,puVar15 + 0xc);
            plVar5 = (longlong *)FUN_1400037b0(&local_2c0,uVar8);
            if (&local_240 != plVar5) {
              if (7 < uVar12) {
                lVar16 = uVar12 * 2;
                if (0xfff < lVar16 + 2U) {
                  if (0x1f < (local_240 - *(longlong *)(local_240 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                    FUN_1402a2d34(*(longlong *)(local_240 + -8),lVar16 + 0x29);
                  }
                }
                FUN_140004c40();
              }
              local_240 = *plVar5;
              lStack_238 = plVar5[1];
              local_230 = plVar5[2];
              uStack_228 = plVar5[3];
              plVar5[2] = 0;
              plVar5[3] = 7;
              *(undefined2 *)plVar5 = 0;
            }
            FUN_140002a40(&local_2c0);
            puVar9 = (undefined4 *)FUN_1400f3188(0x10);
            puVar6 = local_68 + 0x10;
            if (0xf < (ulonglong)local_68[0x13]) {
              puVar6 = (undefined8 *)*puVar6;
            }
            local_220 = puVar9;
            uVar4 = FUN_1402a8d34(puVar6);
            puVar9[1] = uVar4;
            puVar6 = local_68 + 0x14;
            if (0xf < (ulonglong)local_68[0x17]) {
              puVar6 = (undefined8 *)*puVar6;
            }
            uVar4 = FUN_1402a8d34(puVar6);
            puVar9[2] = uVar4;
            puVar6 = local_68 + 0x18;
            if (0xf < (ulonglong)local_68[0x1b]) {
              puVar6 = (undefined8 *)*puVar6;
            }
            uVar4 = FUN_1402a8d34(puVar6);
            *puVar9 = uVar4;
            puVar6 = local_68 + 4;
            if (0xf < (ulonglong)local_68[7]) {
              puVar6 = (undefined8 *)*puVar6;
            }
            if (local_68[6] == 9) {
              iVar3 = memcmp(puVar6,"pow2track",9);
              bVar17 = iVar3 == 0;
            }
            else {
              bVar17 = false;
            }
            *(bool *)(puVar9 + 3) = bVar17;
            puVar9 = *(undefined4 **)(param_2 + 0x48);
            if (puVar9 == *(undefined4 **)(param_2 + 0x50)) {
              FUN_140098c90(param_2 + 0x40,puVar9,local_268);
            }
            else {
              *puVar9 = uVar18;
              local_2a0 = puVar9;
              FUN_140002ef0(puVar9 + 2,&local_260);
              FUN_1400034a0(puVar9 + 10,&local_240);
              *(undefined4 **)(puVar9 + 0x12) = local_220;
              *(longlong *)(param_2 + 0x48) = *(longlong *)(param_2 + 0x48) + 0x50;
            }
            FUN_140002a40(&local_240);
            FUN_140003430(&local_260);
            goto LAB_1400965e5;
          }
        }
        else {
          if (0xf < uVar12) {
            puVar11 = (undefined8 *)*puVar11;
          }
          if ((lVar16 == 9) && (iVar3 = memcmp(puVar11,"pow2track",9), iVar3 == 0))
          goto LAB_1400963d7;
          puVar11 = puVar15 + 4;
          lVar16 = puVar15[6];
          uVar12 = puVar15[7];
          if (0xf < uVar12) {
            puVar11 = (undefined8 *)*puVar11;
          }
          if ((lVar16 == 5) && (iVar3 = memcmp(puVar11,"check",5), iVar3 == 0)) {
            if (4 < (ulonglong)((longlong)puVar6 - (longlong)puVar15 >> 5)) {
              uStack_208 = 0;
              local_200 = 0;
              local_1f8 = 0xf;
              local_210 = 0;
              lStack_1e8 = 0;
              local_1e0 = 0;
              uStack_1d8 = 7;
              local_1f0 = 0;
              local_1d0 = 0;
              local_218[0] = 2;
              plVar5 = puVar15 + 8;
              if (&local_210 != plVar5) {
                if (0xf < (ulonglong)puVar15[0xb]) {
                  plVar5 = (longlong *)*plVar5;
                }
                FUN_140033ce0(&local_210,plVar5,puVar15[10]);
                puVar15 = local_68;
              }
              uVar12 = uStack_1d8;
              uVar18 = local_218[0];
              uVar8 = FUN_140002ef0(local_298,puVar15 + 0xc);
              plVar5 = (longlong *)FUN_1400037b0(&local_2c0,uVar8);
              if (&local_1f0 != plVar5) {
                if (7 < uVar12) {
                  lVar16 = uVar12 * 2;
                  if (0xfff < lVar16 + 2U) {
                    if (0x1f < (local_1f0 - *(longlong *)(local_1f0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                      FUN_1402a2d34(*(longlong *)(local_1f0 + -8),lVar16 + 0x29);
                    }
                  }
                  FUN_140004c40();
                }
                local_1f0 = *plVar5;
                lStack_1e8 = plVar5[1];
                local_1e0 = plVar5[2];
                uStack_1d8 = plVar5[3];
                plVar5[2] = 0;
                plVar5[3] = 7;
                *(undefined2 *)plVar5 = 0;
              }
              FUN_140002a40(&local_2c0);
              uVar8 = FUN_1400f3188(1);
              puVar6 = local_68 + 0x10;
              if (0xf < (ulonglong)local_68[0x13]) {
                puVar6 = (undefined8 *)*puVar6;
              }
              local_1d0 = uVar8;
              iVar3 = FUN_1402a8d34(puVar6);
              *(bool *)uVar8 = iVar3 != 0;
              puVar9 = *(undefined4 **)(param_2 + 0x48);
              if (puVar9 == *(undefined4 **)(param_2 + 0x50)) {
                FUN_140098c90(param_2 + 0x40,puVar9,local_218);
              }
              else {
                *puVar9 = uVar18;
                local_2a0 = puVar9;
                FUN_140002ef0(puVar9 + 2,&local_210);
                FUN_1400034a0(puVar9 + 10,&local_1f0);
                *(undefined8 *)(puVar9 + 0x12) = local_1d0;
                *(longlong *)(param_2 + 0x48) = *(longlong *)(param_2 + 0x48) + 0x50;
              }
              FUN_140002a40(&local_1f0);
              FUN_140003430(&local_210);
              uVar14 = local_2c8;
              goto LAB_140095fd0;
            }
          }
          else {
            puVar11 = puVar15 + 4;
            if (0xf < uVar12) {
              puVar11 = (undefined8 *)*puVar11;
            }
            if (((lVar16 == 4) && (iVar3 = memcmp(puVar11,&DAT_14038c07c,4), iVar3 == 0)) &&
               (6 < (ulonglong)((longlong)puVar6 - (longlong)puVar15 >> 5))) {
              uStack_1b8 = 0;
              local_1b0 = 0;
              local_1a8 = 0xf;
              local_1c0 = 0;
              lStack_198 = 0;
              local_190 = 0;
              uStack_188 = 7;
              local_1a0 = 0;
              local_180 = (undefined4 *)0x0;
              local_1c8[0] = 3;
              plVar5 = puVar15 + 8;
              if (&local_1c0 != plVar5) {
                if (0xf < (ulonglong)puVar15[0xb]) {
                  plVar5 = (longlong *)*plVar5;
                }
                FUN_140033ce0(&local_1c0,plVar5,puVar15[10]);
                puVar15 = local_68;
              }
              uVar12 = uStack_188;
              uVar18 = local_1c8[0];
              uVar8 = FUN_140002ef0(local_298,puVar15 + 0xc);
              plVar5 = (longlong *)FUN_1400037b0(&local_2c0,uVar8);
              if (&local_1a0 != plVar5) {
                if (7 < uVar12) {
                  lVar16 = uVar12 * 2;
                  if (0xfff < lVar16 + 2U) {
                    if (0x1f < (local_1a0 - *(longlong *)(local_1a0 + -8)) - 8U) {
                    /* WARNING: Subroutine does not return */
                      FUN_1402a2d34(*(longlong *)(local_1a0 + -8),lVar16 + 0x29);
                    }
                  }
                  FUN_140004c40();
                }
                local_1a0 = *plVar5;
                lStack_198 = plVar5[1];
                local_190 = plVar5[2];
                uStack_188 = plVar5[3];
                plVar5[2] = 0;
                plVar5[3] = 7;
                *(undefined2 *)plVar5 = 0;
              }
              FUN_140002a40(&local_2c0);
              puVar9 = (undefined4 *)FUN_1400f3188(0xc);
              puVar6 = local_68 + 0x10;
              if (0xf < (ulonglong)local_68[0x13]) {
                puVar6 = (undefined8 *)*puVar6;
              }
              local_180 = puVar9;
              uVar4 = FUN_1402a8d34(puVar6);
              *puVar9 = uVar4;
              puVar6 = local_68 + 0x14;
              if (0xf < (ulonglong)local_68[0x17]) {
                puVar6 = (undefined8 *)*puVar6;
              }
              uVar4 = FUN_1402a8d34(puVar6);
              puVar9[1] = uVar4;
              puVar6 = local_68 + 0x18;
              if (0xf < (ulonglong)local_68[0x1b]) {
                puVar6 = (undefined8 *)*puVar6;
              }
              uVar4 = FUN_1402a8d34(puVar6);
              puVar9[2] = uVar4;
              puVar9 = *(undefined4 **)(param_2 + 0x48);
              if (puVar9 == *(undefined4 **)(param_2 + 0x50)) {
                FUN_140098c90(param_2 + 0x40,puVar9,local_1c8);
              }
              else {
                *puVar9 = uVar18;
                local_2a0 = puVar9;
                FUN_140002ef0(puVar9 + 2,&local_1c0);
                FUN_1400034a0(puVar9 + 10,&local_1a0);
                *(undefined4 **)(puVar9 + 0x12) = local_180;
                *(longlong *)(param_2 + 0x48) = *(longlong *)(param_2 + 0x48) + 0x50;
              }
              FUN_140002a40(&local_1a0);
              FUN_140003430(&local_1c0);
              uVar14 = local_2c8;
              goto LAB_140095fd0;
            }
          }
        }
        uVar14 = local_2c8;
        goto LAB_140095fd0;
      }
    }
LAB_1400965e5:
    uVar14 = local_2c8;
  }
  goto LAB_140095fd0;
}


