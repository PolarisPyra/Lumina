=== FUN_140095950 140095950

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

void FUN_140095950(longlong *param_1,undefined8 *param_2)

{
  int *piVar1;
  ushort uVar2;
  ulonglong uVar3;
  int iVar4;
  int iVar5;
  undefined8 uVar6;
  longlong *plVar7;
  ushort *puVar8;
  ulonglong uVar9;
  undefined8 *puVar10;
  undefined8 *******pppppppuVar11;
  longlong lVar12;
  longlong lVar13;
  undefined4 uVar14;
  undefined1 auStack_1f8 [32];
  longlong local_1d8;
  longlong local_1d0;
  undefined8 uStack_1c8;
  undefined8 local_1c0;
  undefined8 local_1b8;
  longlong local_1b0;
  undefined8 local_1a8;
  undefined8 uStack_1a0;
  longlong local_198;
  undefined8 local_190;
  longlong *local_188;
  longlong *plStack_180;
  undefined8 local_178;
  undefined8 local_170;
  undefined1 local_168 [32];
  undefined1 local_148 [32];
  undefined8 *local_128;
  undefined8 *******local_120;
  undefined8 uStack_118;
  ulonglong local_110;
  ulonglong local_108;
  undefined8 *******local_f8;
  undefined8 uStack_f0;
  undefined8 local_e8;
  ulonglong uStack_e0;
  undefined8 *******local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  ulonglong uStack_c0;
  longlong local_b8;
  longlong lStack_b0;
  undefined8 local_a8;
  longlong local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  undefined8 uStack_70;
  undefined8 local_68;
  undefined8 *******local_60 [3];
  ulonglong local_48;
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_1f8;
  local_1d0 = 0;
  uStack_1c8 = 0;
  local_1c0 = 0;
  local_1b8 = 0;
  local_128 = param_2;
  FUN_140003b50(&local_1d0,L"*.lua",5);
  puVar10 = param_2;
  if (7 < (ulonglong)param_2[3]) {
    puVar10 = (undefined8 *)*param_2;
  }
  local_188 = (longlong *)0x0;
  plStack_180 = (longlong *)0x0;
  local_178 = 0;
  local_170 = 0;
  FUN_140003b50(&local_188,puVar10,param_2[2]);
  local_1a8 = 0;
  uStack_1a0 = 0;
  local_198 = 0;
  local_190 = 0;
  FUN_140003b50(&local_1a8,L"scripts",7);
  uVar6 = FUN_14000ce10(local_148,&DAT_140406880,&local_1a8);
  uVar6 = FUN_14000ce10(local_168,uVar6,&local_188);
  FUN_14000ce10(local_60,uVar6,&local_1d0);
  FUN_140002a40(local_168);
  FUN_140002a40(local_148);
  FUN_140002a40(&local_1a8);
  FUN_140002a40(&local_188);
  FUN_140002a40(&local_1d0);
  lVar12 = *param_1;
  FUN_1400980b0(param_1,param_1,*(undefined8 *)(lVar12 + 8));
  *(longlong *)(lVar12 + 8) = lVar12;
  *(longlong *)lVar12 = lVar12;
  *(longlong *)(lVar12 + 0x10) = lVar12;
  param_1[1] = 0;
  local_98 = 0;
  uStack_90 = 0;
  local_88 = 0;
  uStack_80 = 0;
  local_78 = 0;
  uStack_70 = 0;
  local_68 = 0;
  FUN_140125ab4(&local_98);
  pppppppuVar11 = local_60;
  if (7 < local_48) {
    pppppppuVar11 = local_60[0];
  }
  iVar4 = FUN_140125dac(&local_98,pppppppuVar11,0);
  do {
    do {
      if (iVar4 == 0) {
        FUN_140125cb8(&local_98);
        FUN_140002a40(local_60);
        FUN_140002a40(param_2);
        return;
      }
      iVar4 = FUN_14012609c(&local_98);
      iVar5 = FUN_140126658(&local_98);
    } while ((iVar5 != 0) || (iVar5 = (**(code **)(local_98 + 0x70))(&local_98,0x10), iVar5 != 0));
    uStack_f0 = 0;
    local_e8 = 0;
    uStack_e0 = 7;
    local_f8 = (undefined8 *******)0x0;
    uStack_d0 = 0;
    local_c8 = 0;
    uStack_c0 = 7;
    local_d8 = (undefined8 *******)0x0;
    local_b8 = 0;
    lStack_b0 = 0;
    local_a8 = 0;
    plVar7 = (longlong *)FUN_1401262f4(&local_98,&local_1b0);
    local_120 = (undefined8 *******)0x0;
    uStack_118 = 0;
    local_110 = 0;
    local_108 = 0;
    lVar12 = -1;
    do {
      lVar12 = lVar12 + 1;
    } while (*(short *)(*plVar7 + lVar12 * 2) != 0);
    FUN_140003b50(&local_120);
    LOCK();
    piVar1 = (int *)(local_1b0 + -8);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 < 2) {
      (**(code **)(**(longlong **)(local_1b0 + -0x18) + 8))();
    }
    plVar7 = (longlong *)FUN_14012622c(&local_98,&local_1d8);
    lVar12 = -1;
    do {
      lVar12 = lVar12 + 1;
    } while (*(short *)(*plVar7 + lVar12 * 2) != 0);
    local_1d0 = 0;
    uStack_1c8 = 0;
    local_1c0 = 0;
    local_1b8 = 0;
    FUN_140003b50(&local_1d0);
    FUN_140003010(&local_d8,&local_1d0);
    FUN_140002a40(&local_1d0);
    LOCK();
    piVar1 = (int *)(local_1d8 + -8);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 < 2) {
      (**(code **)(**(longlong **)(local_1d8 + -0x18) + 8))();
    }
    pppppppuVar11 = &local_120;
    if (7 < local_108) {
      pppppppuVar11 = local_120;
    }
    uVar14 = FUN_14000cf80(&local_f8,pppppppuVar11,local_110);
    FUN_140095ed0(uVar14,&local_f8);
    FUN_140020570(param_1,&local_1a8,&local_120);
    if (*(char *)(local_198 + 0x19) == '\0') {
      puVar8 = (ushort *)(local_198 + 0x20);
      uVar3 = *(ulonglong *)(local_198 + 0x30);
      if (7 < *(ulonglong *)(local_198 + 0x38)) {
        puVar8 = *(ushort **)puVar8;
      }
      pppppppuVar11 = &local_120;
      if (7 < local_108) {
        pppppppuVar11 = local_120;
      }
      uVar9 = local_110;
      if (uVar3 < local_110) {
        uVar9 = uVar3;
      }
      lVar12 = local_198;
      if (uVar9 != 0) {
        lVar13 = (longlong)pppppppuVar11 - (longlong)puVar8;
        do {
          uVar2 = *(ushort *)(lVar13 + (longlong)puVar8);
          if (uVar2 != *puVar8) {
            if (*puVar8 <= uVar2) goto LAB_140095dbf;
            goto LAB_140095cf1;
          }
          puVar8 = puVar8 + 1;
          uVar9 = uVar9 - 1;
        } while (uVar9 != 0);
      }
      if (local_110 < uVar3) goto LAB_140095cf1;
    }
    else {
LAB_140095cf1:
      if (param_1[1] == 0x1af286bca1af286) {
                    /* WARNING: Subroutine does not return */
        FUN_140008790();
      }
      lVar12 = *param_1;
      plStack_180 = (longlong *)0x0;
      local_188 = param_1;
      plVar7 = (longlong *)FUN_1400f3188(0x98);
      plStack_180 = plVar7;
      FUN_1400034a0(plVar7 + 4,&local_120);
      plVar7[10] = 0;
      plVar7[0xb] = 0;
      plVar7[0xe] = 0;
      plVar7[0xf] = 0;
      plVar7[0x10] = 0;
      plVar7[0x11] = 0;
      plVar7[8] = 0;
      plVar7[9] = 0;
      plVar7[10] = 0;
      plVar7[0xb] = 7;
      *(undefined2 *)(plVar7 + 8) = 0;
      plVar7[0xc] = 0;
      plVar7[0xd] = 0;
      plVar7[0xe] = 0;
      plVar7[0xf] = 7;
      *(undefined2 *)(plVar7 + 0xc) = 0;
      plVar7[0x10] = 0;
      plVar7[0x11] = 0;
      plVar7[0x12] = 0;
      *plVar7 = lVar12;
      plVar7[1] = lVar12;
      plVar7[2] = lVar12;
      *(undefined2 *)(plVar7 + 3) = 0;
      plStack_180 = (longlong *)0x0;
      lVar12 = FUN_140007ce0(param_1,&local_1a8,plVar7);
    }
LAB_140095dbf:
    if ((undefined8 ********)(lVar12 + 0x40) != &local_f8) {
      pppppppuVar11 = &local_f8;
      if (7 < uStack_e0) {
        pppppppuVar11 = local_f8;
      }
      FUN_14000cf80((undefined8 *******)(lVar12 + 0x40),pppppppuVar11,local_e8);
    }
    if ((undefined8 ********)(lVar12 + 0x60) != &local_d8) {
      pppppppuVar11 = &local_d8;
      if (7 < uStack_c0) {
        pppppppuVar11 = local_d8;
      }
      FUN_14000cf80((undefined8 *******)(lVar12 + 0x60),pppppppuVar11,local_c8);
    }
    if ((longlong *)(lVar12 + 0x80) != &local_b8) {
      FUN_140098150((longlong *)(lVar12 + 0x80),local_b8,(lStack_b0 - local_b8) / 0x50);
    }
    FUN_140002a40(&local_120);
    FUN_14003e4c0(&local_b8);
    FUN_140002a40(&local_d8);
    FUN_140002a40(&local_f8);
  } while( true );
}


