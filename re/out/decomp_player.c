=== FUN_14000a830 14000a830

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14000a830(DWORD_PTR param_1,int param_2,float param_3)

{
  undefined8 *puVar1;
  double *pdVar2;
  undefined4 *puVar3;
  undefined4 uVar4;
  int iVar5;
  MMRESULT MVar6;
  longlong *plVar7;
  undefined8 uVar8;
  longlong lVar9;
  int iVar10;
  longlong *plVar11;
  int iVar12;
  int iVar13;
  int iVar14;
  double dVar15;
  double dVar16;
  undefined4 *puVar17;
  double dVar18;
  undefined1 auStackY_148 [32];
  undefined1 local_118;
  int local_114;
  undefined4 *local_f8;
  undefined4 *puStack_f0;
  undefined8 local_e8;
  undefined1 uStack_e0;
  uint7 uStack_df;
  undefined8 local_d8;
  undefined8 uStack_d0;
  undefined8 local_c8;
  undefined1 uStack_c0;
  undefined7 uStack_bf;
  undefined8 local_b8;
  undefined8 uStack_b0;
  ulonglong local_a8;
  
  local_a8 = DAT_1403f19c0 ^ (ulonglong)auStackY_148;
  if ((*(char *)(param_1 + 0x11) == '\0') && (*(longlong *)(param_1 + 0x78) != 0)) {
    *(undefined1 *)(param_1 + 0x11) = 1;
    uStack_d0 = 0;
    local_d8 = 0;
    *(undefined8 *)(param_1 + 0x18) = 0;
    *(undefined8 *)(param_1 + 0x20) = 0;
    *(undefined8 *)(param_1 + 0x28) = 0;
    *(undefined8 *)(param_1 + 0x30) = 0;
    uStack_b0 = 0;
    local_b8 = 0;
    *(undefined8 *)(param_1 + 0x38) = 0;
    *(undefined8 *)(param_1 + 0x40) = 0;
    plVar7 = (longlong *)FUN_14010423c();
    if (plVar7 == (longlong *)0x0) {
      uVar8 = 0;
    }
    else {
      uVar8 = (**(code **)(*plVar7 + 0xe8))(plVar7);
    }
    lVar9 = FUN_1400e9a50(uVar8);
    *(undefined1 *)(param_1 + 0x58) = *(undefined1 *)(lVar9 + 0x12d0);
    FUN_14000a5a0(param_1);
    *(float *)(param_1 + 0x54) = param_3;
    BASS_ChannelSetAttribute(*(undefined4 *)(param_1 + 8),1,param_3 * *(float *)(param_1 + 0xc));
    if (*(char *)(param_1 + 0x58) == '\0') {
      FUN_14000b020(param_1,*(longlong *)(*(longlong *)(param_1 + 0x78) + 0x180) + 0x328,param_2);
    }
    local_f8 = (undefined4 *)0x0;
    puStack_f0 = (undefined4 *)0x0;
    local_e8 = 0.0;
    lVar9 = *(longlong *)(*(longlong *)(param_1 + 0x78) + 0x180);
    if ((*(int *)(lVar9 + 4) < 1) && (DAT_140406703 == '\0')) {
      FUN_14004b1e0(lVar9,lVar9 + 0x328,&local_f8);
    }
    else {
      FUN_14004beb0(lVar9,lVar9 + 0x328,&local_f8);
    }
    FUN_14004dcc0(local_f8,puStack_f0,(longlong)puStack_f0 - (longlong)local_f8 >> 4,local_118);
    puVar3 = puStack_f0;
    for (puVar17 = local_f8; puVar17 != puVar3; puVar17 = puVar17 + 4) {
      uStack_c0 = 0;
      local_d8 = FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0x78) + 0x180),*puVar17);
      uStack_d0 = CONCAT44(uStack_d0._4_4_,3);
      puVar1 = *(undefined8 **)(param_1 + 0x68);
      if (puVar1 == *(undefined8 **)(param_1 + 0x70)) {
        FUN_14000bd60(param_1 + 0x60,puVar1,&local_d8);
      }
      else {
        *puVar1 = local_d8;
        puVar1[1] = uStack_d0;
        puVar1[2] = local_c8;
        puVar1[3] = CONCAT71(uStack_bf,uStack_c0);
        *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
      }
    }
    if (local_f8 != (undefined4 *)0x0) {
      puVar17 = local_f8;
      if ((0xfff < ((longlong)local_e8 - (longlong)local_f8 & 0xfffffffffffffff0U)) &&
         (puVar17 = *(undefined4 **)(local_f8 + -2),
         0x1f < (ulonglong)((longlong)local_f8 + (-8 - (longlong)puVar17)))) {
                    /* WARNING: Subroutine does not return */
        FUN_1402a2d34();
      }
      FUN_140004c40(puVar17);
    }
    dVar18 = DAT_140398708;
    uStack_e0 = 0;
    local_f8 = DAT_140398818;
    puStack_f0 = (undefined4 *)CONCAT44(puStack_f0._4_4_,2);
    local_e8 = DAT_140398708;
    pdVar2 = *(double **)(param_1 + 0x68);
    if (pdVar2 == *(double **)(param_1 + 0x70)) {
      FUN_14000bd60(param_1 + 0x60,pdVar2,&local_f8);
    }
    else {
      *pdVar2 = (double)DAT_140398818;
      pdVar2[1] = (double)puStack_f0;
      pdVar2[2] = dVar18;
      pdVar2[3] = (double)((ulonglong)uStack_df << 8);
      *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
    }
    lVar9 = *(longlong *)(*(longlong *)(param_1 + 0x78) + 0x180);
    plVar7 = *(longlong **)(lVar9 + 0x360);
    for (plVar11 = *(longlong **)(lVar9 + 0x358); plVar11 != plVar7; plVar11 = plVar11 + 2) {
      uStack_e0 = 0;
      lVar9 = *plVar11;
      local_f8 = (undefined4 *)
                 FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0x78) + 0x180),
                               *(undefined4 *)(lVar9 + 0x20));
      puStack_f0 = (undefined4 *)CONCAT44(puStack_f0._4_4_,2);
      local_e8 = *(double *)(lVar9 + 0x28);
      pdVar2 = *(double **)(param_1 + 0x68);
      if (pdVar2 == *(double **)(param_1 + 0x70)) {
        FUN_14000bd60(param_1 + 0x60,pdVar2,&local_f8);
      }
      else {
        *pdVar2 = (double)local_f8;
        pdVar2[1] = (double)puStack_f0;
        pdVar2[2] = local_e8;
        pdVar2[3] = (double)CONCAT71(uStack_df,uStack_e0);
        *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
      }
    }
    FUN_14000b970(*(longlong *)(param_1 + 0x60),*(longlong *)(param_1 + 0x68),
                  *(longlong *)(param_1 + 0x68) - *(longlong *)(param_1 + 0x60) >> 5);
    dVar18 = DAT_140398678;
    if (*(longlong *)(param_1 + 0x68) - *(longlong *)(param_1 + 0x60) >> 5 != 0) {
      *(double *)(param_1 + 0x38) =
           *(double *)(*(longlong *)(param_1 + 0x68) + -0x20) + DAT_140398678;
    }
    if (*(int *)(param_1 + 8) != 0) {
      uVar8 = BASS_ChannelGetLength(*(int *)(param_1 + 8),0);
      dVar16 = *(double *)(param_1 + 0x38);
      dVar15 = (double)BASS_ChannelBytes2Seconds(*(undefined4 *)(param_1 + 8),uVar8);
      if (dVar16 <= dVar15) {
        uVar8 = BASS_ChannelGetLength(*(undefined4 *)(param_1 + 8),0);
        dVar16 = (double)BASS_ChannelBytes2Seconds(*(undefined4 *)(param_1 + 8),uVar8);
      }
      *(double *)(param_1 + 0x38) = dVar16;
    }
    dVar16 = DAT_140398750;
    iVar5 = 4;
    local_114 = 0;
    lVar9 = *(longlong *)(*(longlong *)(param_1 + 0x78) + 0x180);
    plVar7 = *(longlong **)(lVar9 + 0x378);
    iVar13 = 0;
    for (plVar11 = *(longlong **)(lVar9 + 0x370); plVar11 != plVar7; plVar11 = plVar11 + 2) {
      lVar9 = *plVar11;
      if (iVar13 < *(int *)(lVar9 + 0x20)) {
        iVar12 = 0;
        iVar14 = iVar13;
        do {
          iVar10 = 0;
          if (0 < iVar5) {
            do {
              uStack_e0 = 0;
              if (param_2 <=
                  (int)(((double)iVar10 / (double)iVar5) * dVar16 * dVar18 +
                       (double)(int)((double)iVar12 * dVar18 + (double)local_114))) {
                local_f8 = (undefined4 *)
                           FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0x78) + 0x180));
                local_e8 = (double)CONCAT44(iVar10,iVar14);
                puStack_f0 = (undefined4 *)CONCAT44(puStack_f0._4_4_,1);
                pdVar2 = *(double **)(param_1 + 0x68);
                if (pdVar2 == *(double **)(param_1 + 0x70)) {
                  FUN_14000bd60(param_1 + 0x60,pdVar2,&local_f8);
                }
                else {
                  *pdVar2 = (double)local_f8;
                  pdVar2[1] = (double)puStack_f0;
                  pdVar2[2] = local_e8;
                  pdVar2[3] = (double)CONCAT71(uStack_df,uStack_e0);
                  *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
                }
              }
              iVar10 = iVar10 + 1;
            } while (iVar10 < iVar5);
          }
          iVar14 = iVar14 + 1;
          iVar12 = iVar12 + 0x780;
          lVar9 = *plVar11;
        } while (iVar14 < *(int *)(lVar9 + 0x20));
      }
      local_114 = (int)((double)((*(int *)(lVar9 + 0x20) - iVar13) * 0x780) * dVar18 +
                       (double)local_114);
      iVar5 = *(int *)(lVar9 + 0x24);
      dVar18 = (double)iVar5 / (double)*(int *)(lVar9 + 0x28);
      iVar13 = *(int *)(lVar9 + 0x20);
    }
    lVar9 = *(longlong *)(param_1 + 0x78);
    uVar8 = *(undefined8 *)(lVar9 + 0x180);
    uVar4 = FUN_140048bd0(uVar8,*(undefined8 *)(param_1 + 0x38));
    iVar14 = FUN_140048d30(uVar8,uVar4);
    if (iVar13 < iVar14 + 1) {
      iVar14 = 0;
      do {
        iVar12 = 0;
        if (0 < iVar5) {
          do {
            uStack_e0 = 0;
            if (param_2 <=
                (int)(((double)iVar12 / (double)iVar5) * dVar16 * dVar18 +
                     (double)(int)((double)iVar14 * dVar18 + (double)local_114))) {
              local_f8 = (undefined4 *)
                         FUN_140048b30(*(undefined8 *)(*(longlong *)(param_1 + 0x78) + 0x180));
              local_e8 = (double)CONCAT44(iVar12,iVar13);
              puStack_f0 = (undefined4 *)CONCAT44(puStack_f0._4_4_,1);
              pdVar2 = *(double **)(param_1 + 0x68);
              if (pdVar2 == *(double **)(param_1 + 0x70)) {
                FUN_14000bd60(param_1 + 0x60,pdVar2,&local_f8);
              }
              else {
                *pdVar2 = (double)local_f8;
                pdVar2[1] = (double)puStack_f0;
                pdVar2[2] = local_e8;
                pdVar2[3] = (double)CONCAT71(uStack_df,uStack_e0);
                *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
              }
            }
            iVar12 = iVar12 + 1;
          } while (iVar12 < iVar5);
        }
        iVar13 = iVar13 + 1;
        iVar14 = iVar14 + 0x780;
        lVar9 = *(longlong *)(param_1 + 0x78);
        uVar8 = *(undefined8 *)(lVar9 + 0x180);
        uVar4 = FUN_140048bd0(uVar8,*(undefined8 *)(param_1 + 0x38));
        iVar12 = FUN_140048d30(uVar8,uVar4);
      } while (iVar13 < iVar12 + 1);
    }
    lVar9 = *(longlong *)(lVar9 + 0x180);
    puVar17 = (undefined4 *)FUN_140048b30(lVar9,param_2);
    if ((*(int *)(param_1 + 8) != 0) && (*(char *)(param_1 + 0x58) == '\0')) {
      dVar18 = *(double *)(lVar9 + 0x140);
      dVar16 = (double)puVar17 - dVar18;
      if (dVar16 <= 0.0) {
        dVar16 = 0.0;
      }
      uVar8 = BASS_ChannelSeconds2Bytes(*(int *)(param_1 + 8),dVar16);
      BASS_ChannelSetPosition(*(undefined4 *)(param_1 + 8),uVar8,0);
      uStack_e0 = 0;
      if (dVar18 <= (double)puVar17) {
        local_f8 = puVar17;
      }
      else {
        local_f8 = (undefined4 *)(dVar18 - (double)puVar17);
      }
      puStack_f0 = (undefined4 *)CONCAT44(puStack_f0._4_4_,4);
      pdVar2 = *(double **)(param_1 + 0x68);
      if (pdVar2 == *(double **)(param_1 + 0x70)) {
        FUN_14000bd60(param_1 + 0x60,pdVar2,&local_f8);
      }
      else {
        *pdVar2 = (double)local_f8;
        pdVar2[1] = (double)puStack_f0;
        pdVar2[2] = local_e8;
        pdVar2[3] = (double)((ulonglong)uStack_df << 8);
        *(longlong *)(param_1 + 0x68) = *(longlong *)(param_1 + 0x68) + 0x20;
      }
    }
    iVar5 = FUN_1402a8e70();
    *(int *)(param_1 + 0x48) = iVar5;
    dVar18 = (double)puVar17 * _DAT_140398740;
    *(int *)(param_1 + 0x4c) = (int)dVar18;
    *(int *)(param_1 + 0x50) = iVar5 - (int)dVar18;
    MVar6 = timeSetEvent(0x10,0x10,&LAB_14000b6a0,param_1,1);
    *(MMRESULT *)(param_1 + 0xa0) = MVar6;
    FUN_14000b6b0(param_1,1);
  }
  return;
}


=== FUN_14000b6b0 14000b6b0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_14000b6b0(longlong param_1,int param_2)

{
  longlong lVar1;
  undefined8 uVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  int iVar10;
  undefined8 *puVar11;
  HWND hWnd;
  longlong lVar12;
  undefined8 *puVar13;
  longlong lVar14;
  undefined1 auStack_a8 [32];
  undefined8 *local_88;
  undefined8 uStack_80;
  longlong local_78;
  longlong lStack_70;
  undefined *local_68;
  HWND local_58;
  undefined4 uStack_50;
  undefined4 uStack_4c;
  undefined8 local_48;
  undefined8 uStack_40;
  DWORD local_38;
  undefined8 uStack_34;
  undefined4 uStack_2c;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  if ((DAT_140406540 == 0) || (lVar12 = *(longlong *)(DAT_140406540 + 0x40), lVar12 == 0)) {
    return;
  }
  lVar1 = *(longlong *)(param_1 + 0x78);
  lVar14 = (longlong)param_2;
  iVar10 = FUN_1400f21a0(&DAT_140406920);
  puVar9 = DAT_140406970;
  if (iVar10 != 0) {
LAB_14000b946:
                    /* WARNING: Subroutine does not return */
    FUN_1400f241c(5);
  }
  if (DAT_14040696c != 0x7fffffff) {
    uStack_80 = CONCAT44(uStack_80._4_4_,0x8002);
    puVar13 = (undefined8 *)*DAT_140406970;
    uStack_50 = 0x8002;
    uStack_4c = uStack_80._4_4_;
    for (; (puVar13 != DAT_140406970 &&
           ((((*(int *)(puVar13 + 3) != 0x8002 || (puVar13[2] != lVar12)) || (puVar13[4] != lVar14))
            || (puVar13[5] != lVar1)))); puVar13 = (undefined8 *)*puVar13) {
    }
    if (puVar13 != DAT_140406970) {
      for (puVar11 = (undefined8 *)*puVar13; puVar11 != puVar9; puVar11 = (undefined8 *)*puVar11) {
        if (((*(int *)(puVar11 + 3) != 0x8002) || (puVar11[2] != lVar12)) ||
           ((puVar11[4] != lVar14 || (puVar11[5] != lVar1)))) {
          uVar3 = *(undefined4 *)((longlong)puVar11 + 0x14);
          uVar4 = *(undefined4 *)(puVar11 + 3);
          uVar5 = *(undefined4 *)((longlong)puVar11 + 0x1c);
          uVar2 = puVar11[4];
          uVar6 = puVar11[5];
          uVar7 = puVar11[6];
          uVar8 = puVar11[7];
          *(undefined4 *)(puVar13 + 2) = *(undefined4 *)(puVar11 + 2);
          *(undefined4 *)((longlong)puVar13 + 0x14) = uVar3;
          *(undefined4 *)(puVar13 + 3) = uVar4;
          *(undefined4 *)((longlong)puVar13 + 0x1c) = uVar5;
          puVar13[4] = uVar2;
          puVar13[5] = uVar6;
          puVar13[6] = uVar7;
          puVar13[7] = uVar8;
          puVar13 = (undefined8 *)*puVar13;
        }
      }
    }
    local_88 = (undefined8 *)lVar12;
    local_78 = lVar14;
    lStack_70 = lVar1;
    local_58 = (HWND)lVar12;
    local_48 = lVar14;
    uStack_40 = lVar1;
    if (puVar13 != puVar9) {
      puVar11 = (undefined8 *)puVar13[1];
      *puVar11 = puVar9;
      puVar9[1] = puVar11;
      lVar12 = 0;
      do {
        puVar11 = (undefined8 *)*puVar13;
        FUN_140004c40(puVar13,0x40);
        lVar12 = lVar12 + 1;
        puVar13 = puVar11;
      } while (puVar11 != puVar9);
      DAT_140406978 = DAT_140406978 - lVar12;
    }
    FUN_1400f21a8(&DAT_140406920);
    uVar2 = *(undefined8 *)(param_1 + 0x78);
    hWnd = (HWND)0x0;
    if (DAT_140406540 != 0) {
      hWnd = *(HWND *)(DAT_140406540 + 0x40);
    }
    local_68 = &DAT_140406920;
    iVar10 = FUN_1400f21a0(&DAT_140406920);
    if (iVar10 != 0) goto LAB_14000b946;
    if (DAT_14040696c != 0x7fffffff) {
      uStack_50 = 0x8002;
      local_58 = hWnd;
      local_48 = lVar14;
      uStack_40 = uVar2;
      local_38 = GetTickCount();
      puVar9 = DAT_140406970;
      uStack_34 = 0;
      if (DAT_140406978 == 0x3ffffffffffffff) {
                    /* WARNING: Subroutine does not return */
        FUN_1400f0d38("list too long");
      }
      local_88 = &DAT_140406970;
      uStack_80 = 0;
      puVar11 = (undefined8 *)FUN_1400f3188(0x40);
      puVar11[2] = local_58;
      puVar11[3] = CONCAT44(uStack_4c,uStack_50);
      *(undefined4 *)(puVar11 + 4) = (undefined4)local_48;
      *(undefined4 *)((longlong)puVar11 + 0x24) = local_48._4_4_;
      *(undefined4 *)(puVar11 + 5) = (undefined4)uStack_40;
      *(undefined4 *)((longlong)puVar11 + 0x2c) = uStack_40._4_4_;
      *(DWORD *)(puVar11 + 6) = local_38;
      *(undefined4 *)((longlong)puVar11 + 0x34) = (undefined4)uStack_34;
      *(undefined4 *)(puVar11 + 7) = uStack_34._4_4_;
      *(undefined4 *)((longlong)puVar11 + 0x3c) = uStack_2c;
      DAT_140406978 = DAT_140406978 + 1;
      puVar13 = (undefined8 *)puVar9[1];
      *puVar11 = puVar9;
      puVar11[1] = puVar13;
      puVar9[1] = puVar11;
      *puVar13 = puVar11;
      PostMessageW(hWnd,0,0,0);
      FUN_1400f21a8(&DAT_140406920);
      return;
    }
  }
  DAT_14040696c = 0x7ffffffe;
                    /* WARNING: Subroutine does not return */
  FUN_1400f241c(6);
}


