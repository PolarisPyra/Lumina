=== FUN_1400a5770 1400a5770

void FUN_1400a5770(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  longlong lVar3;
  float fVar4;
  longlong *plVar5;
  undefined1 uVar6;
  int iVar7;
  int iVar8;
  int iVar9;
  undefined8 uVar10;
  double dVar11;
  int iStackX_1c;
  uint in_stack_ffffffffffffff98;
  undefined8 local_48;
  longlong *local_40;
  undefined4 local_38;
  int local_34;
  undefined4 local_20;
  
  lVar3 = *(longlong *)(param_1 + 0x68) + 0x108;
  iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
  if (*(char *)(param_1 + 0x78) == '\0') {
    fVar4 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
    FUN_140010460(lVar3,&local_38,
                  (int)((float)(int)param_3 * fVar4 - (float)*(int *)(param_1 + 0x90)),
                  (int)((float)iStackX_1c * fVar4 - (float)*(int *)(param_1 + 0x94)));
    if (((DAT_1404066da == '\0') ||
        ((*(int *)(*(longlong *)(param_1 + 0x80) + 0x24) - 6U & 0xfffffffb) != 0)) ||
       (*(int *)(*(longlong *)(param_1 + 0x80) + 0x28) != 1)) {
      uVar6 = 1;
    }
    else {
      uVar6 = 0;
    }
    FUN_1400c48d0(*(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8),param_1 + 0x80,local_38,
                  local_20,0xff000000,0xff000000,uVar6);
    return;
  }
  if (*(longlong *)(param_1 + 0x88) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x88) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  local_48 = *(undefined8 *)(param_1 + 0x80);
  local_40 = *(longlong **)(param_1 + 0x88);
  FUN_14000f570(lVar3,&local_38,&local_48,0,in_stack_ffffffffffffff98 & 0xffffff00);
  plVar5 = local_40;
  if (local_40 != (longlong *)0x0) {
    LOCK();
    plVar2 = local_40 + 1;
    lVar3 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar3 == 1) {
      (**(code **)*local_40)(local_40);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  lVar3 = *(longlong *)(param_1 + 0x68);
  fVar4 = *(float *)(lVar3 + 0x3d8);
  iVar9 = (int)((float)(int)param_3 * fVar4 - (float)*(int *)(param_1 + 0x98));
  iVar7 = -iVar9;
  if (-iVar9 < 0) {
    iVar7 = iVar9;
  }
  iVar8 = (int)((float)local_34 - (float)iStackX_1c * fVar4);
  if ((double)iVar7 <= DAT_1403986e0) {
    iVar7 = -iVar8;
    if (-iVar8 < 0) {
      iVar7 = iVar8;
    }
    if ((double)iVar7 <= DAT_1403986e0) {
      return;
    }
  }
  dVar11 = (double)FUN_1402b91cc((double)iVar8,(double)iVar9);
  if ((dVar11 < 0.0) || (DAT_140398680 <= dVar11)) {
    if ((dVar11 < DAT_140398680) || (DAT_1403986a0 < dVar11)) {
      if ((dVar11 < DAT_1403986a0) || (DAT_1403986a8 < dVar11)) {
        if ((dVar11 < DAT_140398830) || (DAT_140398828 < dVar11)) {
          if ((dVar11 < DAT_140398828) || (DAT_140398820 < dVar11)) {
            if (dVar11 < DAT_140398820) {
              return;
            }
            if (0.0 < dVar11) {
              return;
            }
            uVar10 = 10;
          }
          else {
            uVar10 = 3;
          }
        }
        else {
          uVar10 = 9;
        }
      }
      else {
        uVar10 = 7;
      }
    }
    else {
      uVar10 = 2;
    }
  }
  else {
    uVar10 = 8;
  }
  FUN_1400c73c0(*(undefined8 *)(lVar3 + 0xe8),(undefined8 *)(param_1 + 0x80),uVar10);
  return;
}


=== FUN_1400a6b70 1400a6b70

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400a6b70(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  longlong *plVar2;
  float fVar3;
  longlong lVar4;
  undefined8 uVar5;
  int iVar6;
  longlong *plVar7;
  int iVar8;
  int iStackX_1c;
  undefined1 auStack_98 [32];
  int local_78;
  undefined4 local_70;
  undefined1 local_68;
  undefined1 local_58 [4];
  int local_54;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_98;
  local_38 = 0;
  plStack_30 = (longlong *)0x0;
  local_78 = 0;
  local_38 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor);
  if (local_38 == 0) {
    local_38 = 0;
    plStack_30 = (longlong *)0x0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_30 = *(longlong **)(param_1 + 0x60);
  }
  plVar7 = plStack_30;
  lVar4 = local_38;
  fVar3 = *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8);
  iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
  FUN_140010460(*(longlong *)(param_1 + 0x68) + 0x108,local_58,(int)((float)(int)param_3 * fVar3),
                (int)((float)iStackX_1c * fVar3));
  if (*(char *)(param_1 + 0x78) == '\0') {
    iVar8 = *(int *)(lVar4 + 0x38) + *(int *)(lVar4 + 0x3c);
    iVar6 = iVar8 - local_54;
    if (iVar6 < 1) {
      iVar6 = 1;
    }
    else if (0x10 < iVar6) {
      iVar6 = 0x10;
    }
    if (*(int *)(lVar4 + 0x3c) == iVar6) goto LAB_1400a6d93;
    uVar5 = *(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8);
    if (((DAT_1404066da == '\0') || ((*(int *)(lVar4 + 0x24) - 6U & 0xfffffffb) != 0)) ||
       (*(int *)(lVar4 + 0x28) != 1)) {
      local_68 = 1;
    }
    else {
      local_68 = 0;
    }
    iVar8 = iVar8 - iVar6;
  }
  else {
    iVar6 = (local_54 - *(int *)(lVar4 + 0x38)) + 1;
    if (iVar6 < 1) {
      iVar6 = 1;
    }
    else if (0x10 < iVar6) {
      iVar6 = 0x10;
    }
    if (*(int *)(lVar4 + 0x3c) == iVar6) goto LAB_1400a6d93;
    uVar5 = *(undefined8 *)(*(longlong *)(param_1 + 0x68) + 0xe8);
    if (((DAT_1404066da == '\0') || ((*(int *)(lVar4 + 0x24) - 6U & 0xfffffffb) != 0)) ||
       (*(int *)(lVar4 + 0x28) != 1)) {
      local_68 = 1;
      iVar8 = -0x1000000;
    }
    else {
      local_68 = 0;
      iVar8 = -0x1000000;
    }
  }
  local_70 = 0xff000000;
  local_78 = iVar6;
  FUN_1400c48d0(uVar5,&local_38,iVar8,0xff000000);
  lVar4 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar4 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar4 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar7 = *(longlong **)(lVar4 + 0x100);
  *(int *)(*(longlong *)(lVar4 + 0xf8) + 0x120) = iVar6;
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar7 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  plVar7 = plStack_30;
LAB_1400a6d93:
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar7 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar1 = (int *)((longlong)plVar7 + 0xc);
      iVar6 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar6 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return;
}


=== FUN_1400b0120 1400b0120

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400b0120(longlong param_1)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  undefined4 uVar5;
  int iVar6;
  HCURSOR pHVar7;
  undefined1 *puVar8;
  longlong lVar9;
  LPCWSTR lpCursorName;
  longlong *plVar10;
  undefined8 uVar11;
  longlong *plVar12;
  undefined8 uVar13;
  undefined1 uVar14;
  bool bVar15;
  undefined8 extraout_XMM0_Qa;
  undefined4 uVar16;
  undefined4 uVar17;
  undefined4 uVar18;
  undefined4 uVar19;
  undefined4 uVar20;
  undefined4 uVar21;
  undefined4 uVar22;
  undefined4 uVar23;
  undefined4 uVar24;
  undefined4 uVar25;
  undefined4 uVar26;
  undefined4 uVar27;
  undefined1 auStack_1c8 [32];
  int local_1a8;
  undefined4 local_1a0;
  undefined1 local_198;
  undefined1 local_188;
  undefined8 local_184;
  undefined8 uStack_17c;
  undefined8 local_174;
  undefined4 local_16c;
  undefined8 local_168;
  undefined8 uStack_160;
  undefined8 local_158;
  undefined4 local_150;
  undefined4 local_14c;
  undefined8 local_148;
  undefined4 local_140;
  undefined8 local_138;
  longlong *plStack_130;
  int local_128 [2];
  int local_120;
  undefined4 local_118;
  undefined1 local_108 [4];
  undefined4 local_104;
  undefined4 uStack_100;
  undefined4 uStack_fc;
  undefined4 uStack_f8;
  undefined8 local_f4;
  undefined4 local_ec;
  undefined4 local_e8;
  undefined4 uStack_e4;
  undefined4 uStack_e0;
  undefined4 uStack_dc;
  undefined8 local_d8;
  undefined4 local_d0;
  undefined4 local_cc;
  undefined4 local_c8;
  undefined4 local_c4;
  undefined4 local_c0;
  undefined8 local_b8;
  longlong *local_b0;
  tagPOINT local_a8;
  undefined8 local_a0;
  longlong *plStack_98;
  ulonglong local_80;
  
  local_80 = DAT_1403f19c0 ^ (ulonglong)auStack_1c8;
  if (*(longlong *)(param_1 + 0xe8) == 0) {
    return;
  }
  if (*(char *)(*(longlong *)(param_1 + 0xf0) + 0x138) == '\0') {
    if (*(char *)(*(longlong *)(param_1 + 0xf0) + 0x30) != '\0') {
      pHVar7 = LoadCursorW((HINSTANCE)0x0,(LPCWSTR)0x7f88);
      SetCursor(pHVar7);
      return;
    }
    uVar14 = 0;
    local_188 = 0;
    local_184 = 0;
    uStack_17c = 0;
    uVar16 = 0;
    local_174 = 0;
    local_16c = 0;
    uVar17 = 0;
    uVar18 = 0;
    uVar19 = 0;
    uVar20 = 0;
    local_168 = 0;
    uStack_160 = 0;
    local_158 = 0;
    local_150 = 0;
    uVar21 = 0;
    local_14c = 0;
    local_148 = 0;
    local_140 = 0;
    local_138 = 0;
    plStack_130 = (longlong *)0x0;
    if (DAT_1404066cc - 0x8016U < 2) {
      puVar8 = (undefined1 *)FUN_1400afb30(param_1,local_108);
      uVar14 = *puVar8;
      uVar22 = *(undefined4 *)(puVar8 + 4);
      uVar23 = *(undefined4 *)(puVar8 + 8);
      local_184 = *(undefined8 *)(puVar8 + 4);
      uVar24 = *(undefined4 *)(puVar8 + 0xc);
      uVar25 = *(undefined4 *)(puVar8 + 0x10);
      uStack_17c = *(undefined8 *)(puVar8 + 0xc);
      local_174 = *(undefined8 *)(puVar8 + 0x14);
      uVar26 = (undefined4)local_174;
      uVar27 = (undefined4)((ulonglong)local_174 >> 0x20);
      local_16c = *(undefined4 *)(puVar8 + 0x1c);
      uVar17 = *(undefined4 *)(puVar8 + 0x20);
      uVar18 = *(undefined4 *)(puVar8 + 0x24);
      local_168 = *(undefined8 *)(puVar8 + 0x20);
      uVar19 = *(undefined4 *)(puVar8 + 0x28);
      uVar20 = *(undefined4 *)(puVar8 + 0x2c);
      uStack_160 = *(undefined8 *)(puVar8 + 0x28);
      uVar11 = *(undefined8 *)(puVar8 + 0x30);
      uVar16 = *(undefined4 *)(puVar8 + 0x38);
      uVar21 = *(undefined4 *)(puVar8 + 0x3c);
      local_148 = *(undefined8 *)(puVar8 + 0x40);
      local_140 = *(undefined4 *)(puVar8 + 0x48);
      uVar13 = *(undefined8 *)(puVar8 + 0x50);
      plVar12 = *(longlong **)(puVar8 + 0x58);
      *(undefined8 *)(puVar8 + 0x50) = 0;
      *(undefined8 *)(puVar8 + 0x58) = 0;
      local_188 = uVar14;
      local_158 = uVar11;
      local_150 = uVar16;
      local_14c = uVar21;
      local_138 = uVar13;
      plStack_130 = plVar12;
      if (local_b0 != (longlong *)0x0) {
        LOCK();
        plVar10 = local_b0 + 1;
        lVar9 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*local_b0)(local_b0);
          LOCK();
          piVar1 = (int *)((longlong)local_b0 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*local_b0 + 8))(local_b0);
          }
        }
      }
    }
    else {
      plVar12 = (longlong *)0x0;
      uVar13 = 0;
      uVar11 = 0;
      uVar26 = 0;
      uVar27 = 0;
      local_184._0_4_ = 0;
      local_184._4_4_ = 0;
      uStack_17c._0_4_ = 0;
      uStack_17c._4_4_ = 0;
      uVar22 = (undefined4)local_184;
      uVar23 = local_184._4_4_;
      uVar24 = (undefined4)uStack_17c;
      uVar25 = uStack_17c._4_4_;
    }
    uVar5 = local_16c;
    local_1a8 = 0;
    lVar9 = FUN_1402cebe8(uVar13,0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniNote::RTTI_Type_Descriptor);
    plVar10 = (longlong *)0x0;
    if (lVar9 != 0) {
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar12 + 1) = (int)plVar12[1] + 1;
        UNLOCK();
      }
      plVar10 = plVar12;
    }
    local_f4 = CONCAT44(uVar27,uVar26);
    local_c8 = (undefined4)local_148;
    local_c4 = local_148._4_4_;
    local_c0 = local_140;
    if (plVar12 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar12 + 1) = (int)plVar12[1] + 1;
      UNLOCK();
    }
    local_108[0] = uVar14;
    local_104 = uVar22;
    uStack_100 = uVar23;
    uStack_fc = uVar24;
    uStack_f8 = uVar25;
    local_ec = uVar5;
    local_e8 = uVar17;
    uStack_e4 = uVar18;
    uStack_e0 = uVar19;
    uStack_dc = uVar20;
    local_d8 = uVar11;
    local_d0 = uVar16;
    local_cc = uVar21;
    local_b8 = uVar13;
    local_b0 = plVar12;
    iVar6 = FUN_1400afc30(extraout_XMM0_Qa,local_108);
    if (iVar6 == 0xc) {
      lpCursorName = (LPCWSTR)0x7f86;
    }
    else if (iVar6 == 0xd) {
      lpCursorName = (LPCWSTR)0x7f85;
    }
    else if ((iVar6 == 0xe) || (iVar6 == 0xf)) {
      lpCursorName = (LPCWSTR)0x7f84;
    }
    else {
      lpCursorName = (LPCWSTR)0x7f00;
    }
    pHVar7 = LoadCursorW((HINSTANCE)0x0,lpCursorName);
    SetCursor(pHVar7);
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar10 + 1;
      lVar9 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar9 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar1 = (int *)((longlong)plVar10 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
    if (plVar12 == (longlong *)0x0) {
      return;
    }
    LOCK();
    plVar10 = plVar12 + 1;
    lVar9 = *plVar10;
    *(int *)plVar10 = (int)*plVar10 + -1;
    UNLOCK();
    if ((int)lVar9 != 1) {
      return;
    }
    (**(code **)*plVar12)(plVar12);
    LOCK();
    piVar1 = (int *)((longlong)plVar12 + 0xc);
    iVar6 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar6 == 1) {
      (**(code **)(*plVar12 + 8))(plVar12);
      return;
    }
    return;
  }
  GetCursorPos(&local_a8);
  ScreenToClient(*(HWND *)(param_1 + 0x40),&local_a8);
  FUN_140021560(param_1 + 0x100,&local_a0,(int)((float)local_a8.x * *(float *)(param_1 + 0x3d8)),
                (int)((float)local_a8.y * *(float *)(param_1 + 0x3dc)));
  local_a8.x = local_a8.x - *(int *)(*(longlong *)(param_1 + 0xf0) + 0x150);
  local_a8.y = local_a8.y - *(int *)(*(longlong *)(param_1 + 0xf0) + 0x154);
  FUN_140021560(param_1 + 0x100,local_128,(int)((float)local_a8.x * *(float *)(param_1 + 0x3d8)),
                (int)((float)local_a8.y * *(float *)(param_1 + 0x3dc)));
  iVar6 = 0x20;
  if (*(char *)(*(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180) + 0xc) == '\0') {
    iVar6 = 0x10;
  }
  if ((DAT_1404066cc != 0x8016) && (DAT_1404066cc != 0x8017)) {
    return;
  }
  lVar9 = *(longlong *)(param_1 + 0xf0);
  iVar3 = *(int *)(lVar9 + 0x13c);
  if (iVar3 == 0xc) {
    if ((DAT_1404066da == '\0') || (*(int *)(*(longlong *)(lVar9 + 0x140) + 0x24) == 8)) {
      local_198 = 1;
    }
    else {
      local_198 = 0;
    }
    local_120 = iVar6 - *(int *)(*(longlong *)(lVar9 + 0x140) + 0x3c);
    if (local_128[0] < local_120) {
      local_120 = local_128[0];
    }
    local_1a0 = local_118;
    local_1a8 = -0x1000000;
  }
  else {
    if (iVar3 == 0xd) {
      lVar9 = *(longlong *)(lVar9 + 0x140);
      local_a0 = 0;
      plStack_98 = (longlong *)0x0;
      lVar4 = *(longlong *)(lVar9 + 0x78);
      if (lVar4 != 0) {
        iVar6 = *(int *)(lVar4 + 8);
        do {
          if (iVar6 == 0) goto LAB_1400b0642;
          LOCK();
          iVar3 = *(int *)(lVar4 + 8);
          bVar15 = iVar6 == iVar3;
          if (bVar15) {
            *(int *)(lVar4 + 8) = iVar6 + 1;
          }
          else {
            iVar6 = iVar3;
          }
          UNLOCK();
        } while (!bVar15);
        local_a0 = *(longlong *)(lVar9 + 0x70);
        plStack_98 = *(longlong **)(lVar9 + 0x78);
      }
LAB_1400b0642:
      plVar12 = plStack_98;
      plVar10 = (longlong *)(*(longlong *)(param_1 + 0xf0) + 0x140);
      iVar6 = *(int *)(*plVar10 + 0x24);
      if ((iVar6 == 8) && (local_a0 != 0)) {
        local_198 = 1;
        local_1a0 = local_118;
        local_1a8 = -0x1000000;
        FUN_1400c48d0(*(undefined8 *)(param_1 + 0xe8),&local_a0,0xff000000);
        plVar12 = plStack_98;
      }
      else {
        if ((DAT_1404066da == '\0') || (iVar6 == 8)) {
          local_198 = 1;
        }
        else {
          local_198 = 0;
        }
        local_1a0 = local_118;
        local_1a8 = -0x1000000;
        FUN_1400c48d0(*(undefined8 *)(param_1 + 0xe8),plVar10,0xff000000);
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar10 = plVar12 + 1;
        lVar9 = *plVar10;
        *(int *)plVar10 = (int)*plVar10 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plVar12)(plVar12);
          LOCK();
          piVar1 = (int *)((longlong)plVar12 + 0xc);
          iVar6 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar12 + 8))(plVar12);
          }
        }
      }
      goto LAB_1400b076f;
    }
    if (iVar3 == 0xe) {
      lVar4 = *(longlong *)(lVar9 + 0x140);
      local_1a8 = (*(int *)(lVar4 + 0x38) - local_120) + *(int *)(lVar4 + 0x3c);
      if ((*(int *)(lVar4 + 0x24) == 10) && (*(int *)(lVar4 + 0x28) == 2)) {
        local_1a8 = local_1a8 + *(int *)(lVar4 + 0x3c) / 2 + *(int *)(lVar4 + 0x38);
      }
      if ((DAT_1404066da == '\0') || (*(int *)(lVar4 + 0x24) == 8)) {
        local_198 = 1;
      }
      else {
        local_198 = 0;
      }
      local_1a0 = 0xff000000;
    }
    else {
      if (iVar3 != 0xf) goto LAB_1400b076f;
      lVar4 = *(longlong *)(lVar9 + 0x140);
      local_1a8 = (local_a0._4_4_ - *(int *)(lVar4 + 0x38)) + 1;
      if ((*(int *)(lVar4 + 0x24) == 10) && (*(int *)(lVar4 + 0x28) == 2)) {
        local_1a8 = local_1a8 + *(int *)(lVar4 + 0x3c) / 2 + *(int *)(lVar4 + 0x38);
      }
      if ((DAT_1404066da == '\0') || (*(int *)(lVar4 + 0x24) == 8)) {
        local_198 = 1;
      }
      else {
        local_198 = 0;
      }
      local_1a0 = 0xff000000;
      local_120 = -0x1000000;
    }
  }
  FUN_1400c48d0(*(longlong *)(param_1 + 0xe8),lVar9 + 0x140,local_120,0xff000000);
LAB_1400b076f:
  lVar9 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
  if (*(longlong *)(lVar9 + 0x30) - *(longlong *)(lVar9 + 0x28) >> 4 != 0) {
    FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
  }
  return;
}


=== FUN_1400e3060 1400e3060

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400e3060(longlong param_1,ulonglong param_2,short param_3)

{
  longlong *plVar1;
  int iVar2;
  longlong lVar3;
  undefined8 *puVar4;
  longlong lVar5;
  ulonglong uVar6;
  char cVar7;
  SHORT SVar8;
  uint uVar9;
  longlong *plVar10;
  longlong lVar11;
  longlong *plVar12;
  longlong lVar13;
  int *piVar14;
  undefined8 uVar15;
  int iVar16;
  uint uVar17;
  int iVar18;
  int iVar19;
  float fVar20;
  undefined1 auStack_138 [32];
  int local_118;
  undefined4 local_110;
  undefined1 local_108;
  int local_f8 [20];
  undefined8 local_a8;
  undefined8 uStack_a0;
  undefined8 local_98;
  undefined8 uStack_90;
  undefined8 local_88;
  undefined8 uStack_80;
  undefined8 local_78;
  int local_70;
  undefined1 local_68 [20];
  int local_54;
  longlong local_48;
  longlong *plStack_40;
  tagPOINT local_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_138;
  uVar6 = param_2 >> 2;
  SVar8 = GetKeyState(9);
  iVar19 = (int)param_3 + *(int *)(param_1 + 0x3e0);
  *(int *)(param_1 + 0x3e0) = iVar19;
  if ((((param_2 >> 3 & 1) == 0) && ((uVar6 & 1) == 0)) && (-1 < SVar8)) {
    local_a8 = 0;
    uStack_a0 = 0;
    local_98 = 0;
    uStack_90 = 0;
    local_88 = 0;
    uStack_80 = 0;
    lVar11 = 0;
    local_78 = 0;
    local_70 = 0;
    lVar13 = *(longlong *)(param_1 + 0x110);
    if (((lVar13 != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
       (cVar7 = FUN_14001b080(param_1 + 0x108,lVar13,&local_a8), cVar7 != '\0')) {
      iVar16 = 2;
      if (*(longlong *)(param_1 + 0x128) == 0) {
        iVar18 = 1;
      }
      else {
        iVar2 = *(int *)(lVar13 + 0x48);
        if (iVar2 == 1) {
          iVar18 = 2;
        }
        else if (iVar2 == 2) {
          iVar18 = 3;
        }
        else if (iVar2 == 3) {
          iVar18 = 4;
        }
        else if (iVar2 == 4) {
          iVar18 = 5;
        }
        else if (iVar2 == 5) {
          iVar18 = 10;
        }
        else if (iVar2 == 6) {
          iVar18 = 0x14;
        }
        else if (iVar2 == 7) {
          iVar18 = 0x28;
        }
        else if (iVar2 == 8) {
          iVar18 = 0x50;
        }
        else {
          iVar18 = 1;
          if (8 < iVar2) {
            iVar18 = 0xa0;
          }
        }
      }
      iVar18 = (iVar19 * 4) / iVar18;
      if ((*(longlong *)(param_1 + 0x110) == 0) || (*(longlong *)(param_1 + 0x128) == 0)) {
        iVar16 = 1;
      }
      else {
        iVar2 = *(int *)(*(longlong *)(param_1 + 0x110) + 0x48);
        if (iVar2 != 1) {
          if (iVar2 == 2) {
            iVar16 = 3;
          }
          else if (iVar2 == 3) {
            iVar16 = 4;
          }
          else if (iVar2 == 4) {
            iVar16 = 5;
          }
          else if (iVar2 == 5) {
            iVar16 = 10;
          }
          else if (iVar2 == 6) {
            iVar16 = 0x14;
          }
          else if (iVar2 == 7) {
            iVar16 = 0x28;
          }
          else if (iVar2 == 8) {
            iVar16 = 0x50;
          }
          else {
            iVar16 = 1;
            if (8 < iVar2) {
              iVar16 = 0xa0;
            }
          }
        }
      }
      iVar16 = iVar16 * iVar18;
      *(int *)(param_1 + 0x3e0) = iVar19 - ((int)(iVar16 + (iVar16 >> 0x1f & 3U)) >> 2);
      iVar18 = *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) + iVar18;
      if (iVar18 < 1) {
        iVar18 = 0;
      }
      *(int *)(*(longlong *)(param_1 + 0xf8) + 0x40) = iVar18;
      FUN_1400f576c(param_1);
      plVar10 = (longlong *)FUN_14010423c();
      if (plVar10 != (longlong *)0x0) {
        lVar11 = (**(code **)(*plVar10 + 0xe8))(plVar10);
      }
      (**(code **)(*(longlong *)(lVar11 + 0x7d20) + 0x748))();
      FUN_1400dd3a0(param_1);
      return 1;
    }
LAB_1400e37b7:
    uVar15 = 1;
  }
  else {
    iVar16 = -iVar19;
    if (-iVar19 < 0) {
      iVar16 = iVar19;
    }
    if (0x77 < iVar16) {
      lVar13 = 0;
      uVar17 = 0;
      *(undefined4 *)(param_1 + 0x3e0) = 0;
      if ((param_2 >> 3 & 1) == 0) {
        if ((uVar6 & 1) == 0) {
          if (SVar8 < 0) {
            local_f8[0] = 0x8019;
            local_f8[1] = 0x801a;
            local_f8[2] = 0x801b;
            local_f8[3] = 0x801d;
            local_f8[4] = 0x801e;
            local_f8[5] = 0x801c;
            local_f8[6] = 0x801f;
            local_f8[7] = 0x8020;
            local_f8[8] = 0x8021;
            local_f8[9] = 0x8022;
            local_f8[10] = 0x8023;
            local_f8[0xb] = 0x8025;
            local_f8[0xc] = 0x8026;
            local_f8[0xd] = 0x8027;
            local_f8[0xe] = 0x8028;
            local_f8[0xf] = 0x8029;
            local_f8[0x10] = 0x802a;
            local_f8[0x11] = 0x802b;
            local_f8[0x12] = 0x8104;
            uVar9 = 0;
            piVar14 = local_f8;
            do {
              if (DAT_1404066c8 == *piVar14) {
                uVar17 = uVar9;
                break;
              }
              uVar9 = uVar9 + 1;
              piVar14 = piVar14 + 1;
            } while (uVar9 < 0x13);
            lVar13 = 0x14;
            if (0 < iVar19) {
              lVar13 = 0x12;
            }
            DAT_1404066c8 = local_f8[(ulonglong)(lVar13 + (int)uVar17) % 0x13];
            return 1;
          }
        }
        else if (-1 < SVar8) {
          piVar14 = &DAT_1403f2698;
          if (iVar19 < 1) {
            do {
              iVar19 = *piVar14;
              if (*piVar14 < DAT_1404066d0) goto LAB_1400e382b;
              piVar14 = piVar14 + 1;
            } while (piVar14 != &DAT_1403f26d4);
            iVar19 = DAT_1403f26d0;
LAB_1400e382b:
            DAT_1404066d0 = iVar19;
          }
          else {
            iVar19 = DAT_1403f2698;
            do {
              iVar16 = *piVar14;
              if (iVar16 <= DAT_1404066d0) break;
              piVar14 = piVar14 + 1;
              iVar19 = iVar16;
            } while (piVar14 != &DAT_1403f26d4);
            DAT_1404066d0 = iVar19;
          }
          plVar10 = (longlong *)FUN_14010423c();
          if (plVar10 != (longlong *)0x0) {
            (**(code **)(*plVar10 + 0xe8))(plVar10);
          }
          CMFCToolBarComboBoxButton::SelectItemAll(0x802d,(longlong)DAT_1404066d0);
          CMFCToolBarComboBoxButton::SelectItemAll(0x802e,(longlong)DAT_1404066d4);
          return 1;
        }
      }
      else if (((uVar6 & 1) == 0) && (-1 < SVar8)) {
        local_48 = 0;
        plStack_40 = (longlong *)0x0;
        if ((undefined8 *)**(longlong **)(param_1 + 0xf8) == (undefined8 *)0x0) {
LAB_1400e352e:
          plVar10 = plStack_40;
LAB_1400e3532:
          local_a8 = 0;
          uStack_a0 = 0;
          local_98 = 0;
          uStack_90 = 0;
          local_88 = 0;
          uStack_80 = 0;
          local_78 = 0;
          local_70 = 0;
          lVar11 = param_1 + 0x108;
          if (((*(longlong *)(param_1 + 0x110) != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
             (cVar7 = FUN_14001b080(lVar11,*(longlong *)(param_1 + 0x110),&local_a8), cVar7 != '\0')
             ) {
            GetCursorPos(&local_38);
            ScreenToClient(*(HWND *)(param_1 + 0x40),&local_38);
            FUN_140010460(lVar11,local_68,(int)((float)local_38.x * *(float *)(param_1 + 0x3d8)),
                          (int)((float)local_38.y * *(float *)(param_1 + 0x3dc)));
            lVar3 = *(longlong *)(param_1 + 0xf8);
            fVar20 = ((float)local_38.y * *(float *)(param_1 + 0x3dc) -
                     (float)*(int *)(lVar3 + 0x24)) / (0.0 - (float)*(int *)(lVar3 + 0x24));
            iVar16 = *(int *)(lVar3 + 0x48);
            iVar18 = -1;
            if (0 < iVar19) {
              iVar18 = 1;
            }
            iVar18 = iVar18 + iVar16;
            iVar19 = 0;
            if (0 < iVar18) {
              iVar19 = iVar18;
            }
            iVar18 = 9;
            if (iVar19 < 9) {
              iVar18 = iVar19;
            }
            *(int *)(lVar3 + 0x48) = iVar18;
            lVar3 = *(longlong *)(param_1 + 0xf8);
            if (*(int *)(lVar3 + 0x48) != iVar16) {
              lVar5 = *(longlong *)(param_1 + 0x110);
              if (((lVar5 != 0) && (*(longlong *)(param_1 + 0x128) != 0)) &&
                 ((cVar7 = FUN_14001b080(lVar11,lVar5,&local_a8), cVar7 != '\0' &&
                  ((0.0 <= fVar20 && (fVar20 <= DAT_140398620)))))) {
                if (*(longlong *)(param_1 + 0x128) == 0) {
                  iVar19 = 1;
                }
                else {
                  iVar16 = *(int *)(lVar5 + 0x48);
                  if (iVar16 == 1) {
                    iVar19 = 2;
                  }
                  else if (iVar16 == 2) {
                    iVar19 = 3;
                  }
                  else if (iVar16 == 3) {
                    iVar19 = 4;
                  }
                  else if (iVar16 == 4) {
                    iVar19 = 5;
                  }
                  else if (iVar16 == 5) {
                    iVar19 = 10;
                  }
                  else if (iVar16 == 6) {
                    iVar19 = 0x14;
                  }
                  else if (iVar16 == 7) {
                    iVar19 = 0x28;
                  }
                  else if (iVar16 == 8) {
                    iVar19 = 0x50;
                  }
                  else {
                    iVar19 = 1;
                    if (8 < iVar16) {
                      iVar19 = 0xa0;
                    }
                  }
                }
                *(int *)(lVar3 + 0x40) =
                     (int)((double)((float)local_54 - (float)local_70 * fVar20) +
                          DAT_140398720 / (double)iVar19);
              }
              FUN_1400f576c(param_1);
              plVar12 = (longlong *)FUN_14010423c();
              if (plVar12 != (longlong *)0x0) {
                lVar13 = (**(code **)(*plVar12 + 0xe8))(plVar12);
              }
              (**(code **)(*(longlong *)(lVar13 + 0x7d20) + 0x748))();
            }
          }
        }
        else {
          iVar16 = (*(code *)**(undefined8 **)**(longlong **)(param_1 + 0xf8))();
          if (iVar16 == 2) {
            lVar3 = **(longlong **)(param_1 + 0xf8);
            local_118 = 0;
            lVar11 = FUN_1402cebe8(*(undefined8 *)(lVar3 + 0x58),0,
                                   &ChuniChartObject::RTTI_Type_Descriptor,
                                   &ChuniNote::RTTI_Type_Descriptor);
            if (lVar11 == 0) {
              plVar10 = (longlong *)0x0;
              lVar11 = 0;
            }
            else {
              if (*(longlong *)(lVar3 + 0x60) != 0) {
                LOCK();
                piVar14 = (int *)(*(longlong *)(lVar3 + 0x60) + 8);
                *piVar14 = *piVar14 + 1;
                UNLOCK();
              }
              plVar10 = *(longlong **)(lVar3 + 0x60);
            }
            local_48 = lVar11;
            plStack_40 = plVar10;
          }
          else {
            iVar16 = (*(code *)**(undefined8 **)**(longlong **)(param_1 + 0xf8))();
            puVar4 = *(undefined8 **)(param_1 + 0xf8);
            if (iVar16 == 3) {
              local_118 = 0;
              lVar11 = FUN_1402cebe8(*puVar4,0,&MargreteViewMouseAction::RTTI_Type_Descriptor,
                                     &MargreteViewMouseActionInsertNote::RTTI_Type_Descriptor);
              if (lVar11 == 0) {
                plVar12 = (longlong *)0x0;
                lVar11 = 0;
              }
              else {
                if (puVar4[1] != 0) {
                  LOCK();
                  piVar14 = (int *)(puVar4[1] + 8);
                  *piVar14 = *piVar14 + 1;
                  UNLOCK();
                }
                plVar12 = (longlong *)puVar4[1];
              }
            }
            else {
              iVar16 = (*(code *)**(undefined8 **)*puVar4)();
              if (iVar16 != 4) goto LAB_1400e352e;
              puVar4 = *(undefined8 **)(param_1 + 0xf8);
              local_118 = 0;
              lVar11 = FUN_1402cebe8(*puVar4,0,&MargreteViewMouseAction::RTTI_Type_Descriptor,
                                     &MargreteViewMouseActionInsertLongChild::RTTI_Type_Descriptor);
              if (lVar11 == 0) {
                plVar12 = (longlong *)0x0;
                lVar11 = 0;
              }
              else {
                if (puVar4[1] != 0) {
                  LOCK();
                  piVar14 = (int *)(puVar4[1] + 8);
                  *piVar14 = *piVar14 + 1;
                  UNLOCK();
                }
                plVar12 = (longlong *)puVar4[1];
              }
            }
            if (*(longlong *)(lVar11 + 0x88) != 0) {
              LOCK();
              piVar14 = (int *)(*(longlong *)(lVar11 + 0x88) + 8);
              *piVar14 = *piVar14 + 1;
              UNLOCK();
            }
            plVar10 = *(longlong **)(lVar11 + 0x88);
            lVar11 = *(longlong *)(lVar11 + 0x80);
            local_48 = lVar11;
            plStack_40 = plVar10;
            if (plVar12 != (longlong *)0x0) {
              LOCK();
              plVar1 = plVar12 + 1;
              lVar3 = *plVar1;
              *(int *)plVar1 = (int)*plVar1 + -1;
              UNLOCK();
              if ((int)lVar3 == 1) {
                (**(code **)*plVar12)(plVar12);
                LOCK();
                piVar14 = (int *)((longlong)plVar12 + 0xc);
                iVar16 = *piVar14;
                *piVar14 = *piVar14 + -1;
                UNLOCK();
                if (iVar16 == 1) {
                  (**(code **)(*plVar12 + 8))(plVar12);
                }
              }
            }
          }
          if (lVar11 == 0) goto LAB_1400e3532;
          local_118 = -1;
          if (0 < iVar19) {
            local_118 = 1;
          }
          local_118 = local_118 + *(int *)(lVar11 + 0x3c);
          iVar19 = 0x10 - local_118;
          if (*(int *)(lVar11 + 0x38) <= 0x10 - local_118) {
            iVar19 = *(int *)(lVar11 + 0x38);
          }
          if (((DAT_1404066da == '\0') || ((*(int *)(lVar11 + 0x24) - 6U & 0xfffffffb) != 0)) ||
             (*(int *)(lVar11 + 0x28) != 1)) {
            local_108 = 1;
          }
          else {
            local_108 = 0;
          }
          local_110 = 0xff000000;
          FUN_1400c48d0(*(undefined8 *)(param_1 + 0xe8),&local_48,iVar19,0xff000000);
          lVar13 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
          if (*(longlong *)(lVar13 + 0x30) - *(longlong *)(lVar13 + 0x28) >> 4 != 0) {
            FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
          }
          plVar10 = plStack_40;
        }
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          plVar12 = plVar10 + 1;
          lVar13 = *plVar12;
          *(int *)plVar12 = (int)*plVar12 + -1;
          UNLOCK();
          if ((int)lVar13 == 1) {
            (**(code **)*plVar10)(plVar10);
            LOCK();
            piVar14 = (int *)((longlong)plVar10 + 0xc);
            iVar19 = *piVar14;
            *piVar14 = *piVar14 + -1;
            UNLOCK();
            if (iVar19 == 1) {
              (**(code **)(*plVar10 + 8))(plVar10);
            }
          }
        }
        goto LAB_1400e37b7;
      }
    }
    uVar15 = FUN_1400f5620(param_1);
  }
  return uVar15;
}


