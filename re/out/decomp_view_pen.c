=== FUN_1400a5b60 1400a5b60

ulonglong FUN_1400a5b60(undefined8 param_1,longlong param_2,char *param_3)

{
  int *piVar1;
  int iVar2;
  char cVar3;
  int iVar4;
  ulonglong in_RAX;
  longlong lVar5;
  longlong *plVar6;
  ulonglong uVar7;
  longlong *plVar8;
  bool bVar9;
  
  iVar2 = DAT_1404066c8;
  if (DAT_1404066cc != 0x8016) {
LAB_1400a5d81:
    return in_RAX & 0xffffffffffffff00;
  }
  cVar3 = *(char *)(*(longlong *)(*(longlong *)(param_2 + 0xe8) + 0x180) + 0xc);
  in_RAX = 0x20;
  if (cVar3 == '\0') {
    in_RAX = 0x10;
  }
  if ((*(int *)(param_3 + 0x48) != 4) &&
     ((*(float *)(param_3 + 0x10) < (float)(int)(-(uint)(cVar3 != '\0') & 0xfffffff0) ||
      ((float)(int)in_RAX < *(float *)(param_3 + 0x10))))) goto LAB_1400a5d81;
  if (*param_3 == '\0') {
    return 1;
  }
  plVar8 = (longlong *)0x0;
  lVar5 = FUN_1402cebe8(*(undefined8 *)(param_3 + 0x50),0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  if (lVar5 == 0) {
    lVar5 = 0;
  }
  else {
    if (*(longlong *)(param_3 + 0x58) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_3 + 0x58) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar8 = *(longlong **)(param_3 + 0x58);
  }
  if (lVar5 == 0) {
    uVar7 = 0;
    goto LAB_1400a5d3d;
  }
  if (*(int *)(param_3 + 0x48) == 2) {
    if ((iVar2 == 0x801d) || (iVar2 == 0x801e)) {
      bVar9 = *(int *)(lVar5 + 0x24) == 6;
    }
    else if (iVar2 == 0x8026) {
      bVar9 = *(int *)(lVar5 + 0x24) == 8;
    }
    else if ((iVar2 == 0x8027) || (iVar2 == 0x8028)) {
      bVar9 = *(int *)(lVar5 + 0x24) == 9;
    }
    else {
      if (iVar2 != 0x8029) {
        if ((iVar2 == 0x802a) && (*(int *)(lVar5 + 0x24) == 10)) {
          uVar7 = 0;
          goto LAB_1400a5d3d;
        }
        goto LAB_1400a5d3b;
      }
      bVar9 = *(int *)(lVar5 + 0x24) == 10;
    }
    if (bVar9) {
LAB_1400a5d31:
      uVar7 = 0;
      goto LAB_1400a5d3d;
    }
  }
  else {
    for (plVar6 = *(longlong **)(lVar5 + 0x58); plVar6 != *(longlong **)(lVar5 + 0x60);
        plVar6 = plVar6 + 2) {
      if (*(int *)(*plVar6 + 0x24) == 7) goto LAB_1400a5d31;
    }
    iVar4 = *(int *)(lVar5 + 0x24);
    if ((iVar4 - 1U < 4) || ((iVar4 - 5U < 2 && (*(int *)(lVar5 + 0x28) - 5U < 2)))) {
      if ((iVar2 - 0x801fU < 5) || (iVar2 == 0x8025)) goto LAB_1400a5d3b;
      if (3 < iVar4 - 1U) goto LAB_1400a5d0e;
    }
    else {
LAB_1400a5d0e:
      if ((iVar4 != 7) && ((1 < iVar4 - 5U || (1 < *(int *)(lVar5 + 0x28) - 5U))))
      goto LAB_1400a5d31;
    }
    if (2 < iVar2 - 0x8026U) goto LAB_1400a5d31;
  }
LAB_1400a5d3b:
  uVar7 = 1;
LAB_1400a5d3d:
  if (plVar8 != (longlong *)0x0) {
    LOCK();
    plVar6 = plVar8 + 1;
    lVar5 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar8)(plVar8);
      LOCK();
      piVar1 = (int *)((longlong)plVar8 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar8 + 8))(plVar8);
      }
    }
  }
  return uVar7;
}


=== FUN_1400a5da0 1400a5da0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400a5da0(longlong param_1)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  undefined8 *puVar4;
  undefined8 uVar5;
  bool bVar6;
  bool bVar7;
  longlong lVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  uint uVar11;
  longlong *plVar12;
  longlong *plVar13;
  uint uVar14;
  undefined4 uVar15;
  longlong *plVar16;
  undefined4 uVar17;
  longlong *plVar18;
  longlong lVar19;
  undefined8 uVar20;
  undefined4 uVar21;
  longlong lVar22;
  float fVar23;
  undefined1 auStack_108 [32];
  undefined4 local_e8;
  undefined4 local_e0;
  uint local_d8;
  undefined4 local_d0;
  undefined4 local_c8;
  undefined4 local_c0;
  undefined4 local_b8;
  longlong *local_b0;
  undefined4 local_a8;
  undefined4 local_a0;
  undefined4 local_98;
  undefined4 local_94;
  char local_90;
  uint local_8c;
  longlong local_88;
  longlong *plStack_80;
  longlong local_78;
  longlong *local_70;
  longlong local_68;
  longlong *plStack_60;
  longlong local_58;
  longlong *plStack_50;
  undefined8 local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  iVar3 = DAT_1404066c8;
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_108;
  uVar17 = 0;
  local_94 = 0;
  uVar15 = 0;
  uVar21 = 0;
  local_48 = 0;
  plStack_40 = (longlong *)0x0;
  local_98 = 0;
  local_90 = *(char *)(*(longlong *)(*(longlong *)(*(longlong *)(param_1 + 0x68) + 0xe8) + 0x180) +
                      0xc);
  local_8c = -(uint)(local_90 != '\0') & 0xfffffff0;
  local_68 = 0;
  plStack_60 = (longlong *)0x0;
  local_e8 = 0;
  local_78 = param_1;
  local_68 = FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor);
  if (local_68 == 0) {
    local_68 = 0;
    plStack_60 = (longlong *)0x0;
  }
  else {
    if (*(longlong *)(param_1 + 0x60) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plStack_60 = *(longlong **)(param_1 + 0x60);
  }
  plVar16 = plStack_60;
  lVar19 = local_68;
  lVar22 = *(longlong *)(param_1 + 0x68);
  if (*(longlong *)(lVar22 + 0x100) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(lVar22 + 0x100) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar18 = *(longlong **)(lVar22 + 0x100);
  fVar23 = (float)FUN_1402ad884(*(float *)(param_1 + 0x18) -
                                (float)*(int *)(*(longlong *)(lVar22 + 0xf8) + 0x120) *
                                DAT_14039860c);
  uVar14 = (uint)fVar23;
  uVar11 = 0x1f;
  if (local_90 == '\0') {
    uVar11 = 0xf;
  }
  if (((int)local_8c <= (int)uVar14) && (local_8c = uVar14, (int)uVar11 < (int)uVar14)) {
    local_8c = uVar11;
  }
  if (plVar18 != (longlong *)0x0) {
    LOCK();
    plVar16 = plVar18 + 1;
    lVar22 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar22 == 1) {
      (**(code **)*plVar18)(plVar18);
      LOCK();
      piVar1 = (int *)((longlong)plVar18 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar18 + 8))(plVar18);
      }
    }
    plVar16 = plStack_60;
    lVar19 = local_68;
  }
  lVar22 = local_78;
  uVar10 = DAT_1404066d4;
  uVar9 = DAT_1404066d0;
  if (iVar3 == 0x8019) {
    uVar17 = 1;
LAB_1400a5f4b:
    uVar21 = uVar15;
    uVar15 = local_94;
    local_a0 = local_94;
LAB_1400a5f51:
    lVar19 = *(longlong *)(local_78 + 0x68);
    uVar20 = *(undefined8 *)(lVar19 + 0xe8);
    local_c8 = *(undefined4 *)(local_78 + 0x24);
    if (*(longlong *)(lVar19 + 0x100) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(lVar19 + 0x100) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_88 = *(longlong *)(lVar19 + 0xf8);
    plVar16 = *(longlong **)(lVar19 + 0x100);
    local_d0 = *(undefined4 *)(local_88 + 0x120);
    local_a8 = 0xff000000;
    local_b0 = &local_68;
    local_b8 = uVar9;
    local_c0 = uVar10;
    local_d8 = local_8c;
    local_e0 = 0;
    local_e8 = uVar21;
    plStack_80 = plVar16;
    plVar12 = (longlong *)FUN_1400c5250(uVar20,&local_58,uVar17,uVar15);
    plVar13 = plStack_50;
    lVar19 = *plVar12;
    plVar18 = (longlong *)plVar12[1];
    *plVar12 = 0;
    plVar12[1] = 0;
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar12 = plStack_50 + 1;
      lVar8 = *plVar12;
      *(int *)plVar12 = (int)*plVar12 + -1;
      UNLOCK();
      if ((int)lVar8 == 1) {
        (**(code **)*plStack_50)(plStack_50);
        LOCK();
        piVar1 = (int *)((longlong)plVar13 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar13 + 8))(plVar13);
        }
      }
    }
LAB_1400a6031:
    if (plVar16 != (longlong *)0x0) {
      LOCK();
      plVar13 = plVar16 + 1;
      lVar8 = *plVar13;
      *(int *)plVar13 = (int)*plVar13 + -1;
      UNLOCK();
      if ((int)lVar8 == 1) {
        (**(code **)*plVar16)(plVar16);
        LOCK();
        piVar1 = (int *)((longlong)plVar16 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar16 + 8))(plVar16);
        }
      }
    }
    if (lVar19 == 0) {
      *(undefined1 *)(lVar22 + 0x70) = 1;
      uVar20 = 0;
    }
    else {
      if (plVar18 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar18 + 1) = (int)plVar18[1] + 1;
        UNLOCK();
      }
      *(longlong *)(lVar22 + 0x80) = lVar19;
      plVar16 = *(longlong **)(lVar22 + 0x88);
      *(longlong **)(lVar22 + 0x88) = plVar18;
      if (plVar16 != (longlong *)0x0) {
        LOCK();
        plVar13 = plVar16 + 1;
        lVar22 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar22 == 1) {
          (**(code **)*plVar16)(plVar16);
          LOCK();
          piVar1 = (int *)((longlong)plVar16 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar16 + 8))(plVar16);
          }
        }
      }
      uVar20 = 1;
    }
  }
  else {
    if (iVar3 == 0x801a) {
      uVar17 = 2;
      uVar15 = 2;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x801b) {
      uVar17 = 3;
      uVar15 = 1;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x802b) {
      uVar17 = 4;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x8104) {
      uVar17 = 0xb;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x801d) {
      uVar17 = 6;
      uVar15 = 1;
      local_a0 = local_98;
      goto LAB_1400a5f51;
    }
    if (iVar3 == 0x801e) {
      uVar17 = 6;
      uVar15 = 1;
      local_a0 = local_98;
      goto LAB_1400a5f51;
    }
    if (iVar3 == 0x801c) {
      uVar17 = 5;
      uVar15 = 1;
      local_a0 = local_98;
      goto LAB_1400a5f51;
    }
    if (iVar3 == 0x801f) {
      uVar17 = 7;
      uVar15 = 2;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x8022) {
      uVar17 = 7;
      uVar15 = 3;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x8020) {
      uVar17 = 7;
      uVar15 = 7;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x8021) {
      uVar17 = 7;
      uVar15 = 8;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x8023) {
      uVar17 = 7;
      uVar15 = 9;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x8025) {
      uVar17 = 7;
      uVar15 = 10;
      goto LAB_1400a5f4b;
    }
    if (iVar3 == 0x8026) {
      uVar20 = 8;
    }
    else {
      if ((iVar3 != 0x8027) && (iVar3 != 0x8028)) {
        if (iVar3 == 0x8029) {
          uVar17 = 10;
          uVar15 = 1;
          local_a0 = DAT_1404066d0;
        }
        else {
          if (iVar3 != 0x802a) goto LAB_1400a5f4b;
          uVar17 = 10;
          uVar15 = 1;
          local_a0 = 0;
        }
        goto LAB_1400a5f51;
      }
      uVar20 = 9;
    }
    if (lVar19 == 0) {
      uVar20 = 0;
      plVar18 = plStack_40;
      goto LAB_1400a65fd;
    }
    if (*(int *)(lVar19 + 0x24) == 7) {
      plStack_80 = (longlong *)0x0;
      local_88 = lVar19;
      if (plVar16 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar16 + 1) = (int)plVar16[1] + 1;
        UNLOCK();
        plStack_80 = plStack_60;
        local_88 = local_68;
      }
      bVar7 = true;
      bVar6 = false;
    }
    else {
      for (plVar16 = *(longlong **)(lVar19 + 0x58); plVar16 != *(longlong **)(lVar19 + 0x60);
          plVar16 = plVar16 + 2) {
        if (*(int *)(*plVar16 + 0x24) == 7) {
          if (plVar16[1] != 0) {
            LOCK();
            piVar1 = (int *)(plVar16[1] + 8);
            *piVar1 = *piVar1 + 1;
            UNLOCK();
          }
          local_88 = *plVar16;
          plStack_80 = (longlong *)plVar16[1];
          goto LAB_1400a626b;
        }
      }
      local_88 = 0;
      plStack_80 = (longlong *)0x0;
LAB_1400a626b:
      bVar7 = false;
      bVar6 = true;
    }
    plVar16 = plStack_80;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      *(int *)(plStack_80 + 1) = (int)plStack_80[1] + 1;
      UNLOCK();
    }
    plStack_50 = plStack_80;
    local_58 = local_88;
    if ((bVar6) && (plStack_80 != (longlong *)0x0)) {
      LOCK();
      plVar18 = plStack_80 + 1;
      lVar22 = *plVar18;
      *(int *)plVar18 = (int)*plVar18 + -1;
      UNLOCK();
      if ((int)lVar22 == 1) {
        (**(code **)*plStack_80)(plStack_80);
        LOCK();
        piVar1 = (int *)((longlong)plVar16 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar16 + 8))(plVar16);
        }
      }
    }
    if ((bVar7) && (plVar16 != (longlong *)0x0)) {
      LOCK();
      plVar18 = plVar16 + 1;
      lVar22 = *plVar18;
      *(int *)plVar18 = (int)*plVar18 + -1;
      UNLOCK();
      if ((int)lVar22 == 1) {
        (**(code **)*plVar16)(plVar16);
        LOCK();
        piVar1 = (int *)((longlong)plVar16 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar16 + 8))(plVar16);
        }
      }
    }
    lVar22 = local_78;
    if (local_58 != 0) {
LAB_1400a6449:
      FUN_1400c73c0(*(undefined8 *)(*(longlong *)(lVar22 + 0x68) + 0xe8),&local_58,2);
      local_c0 = DAT_1404066d4;
      local_b8 = DAT_1404066d0;
      lVar19 = *(longlong *)(lVar22 + 0x68);
      uVar5 = *(undefined8 *)(lVar19 + 0xe8);
      local_c8 = *(undefined4 *)(lVar22 + 0x24);
      if (*(longlong *)(lVar19 + 0x100) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(lVar19 + 0x100) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      local_88 = *(longlong *)(lVar19 + 0xf8);
      plVar16 = *(longlong **)(lVar19 + 0x100);
      local_d0 = *(undefined4 *)(local_88 + 0x120);
      local_a0 = 0;
      local_a8 = 0xff000000;
      local_b0 = &local_58;
      local_d8 = local_8c;
      local_e0 = 0;
      local_e8 = 0;
      plStack_80 = plVar16;
      plVar13 = (longlong *)FUN_1400c5250(uVar5,&local_78,uVar20,1);
      lVar19 = *plVar13;
      plVar18 = (longlong *)plVar13[1];
      *plVar13 = 0;
      plVar13[1] = 0;
      if (local_70 != (longlong *)0x0) {
        LOCK();
        plVar13 = local_70 + 1;
        lVar8 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*local_70)(local_70);
          LOCK();
          piVar1 = (int *)((longlong)local_70 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*local_70 + 8))(local_70);
          }
        }
      }
      if (plVar16 != (longlong *)0x0) {
        LOCK();
        plVar13 = plVar16 + 1;
        lVar8 = *plVar13;
        *(int *)plVar13 = (int)*plVar13 + -1;
        UNLOCK();
        if ((int)lVar8 == 1) {
          (**(code **)*plVar16)(plVar16);
          LOCK();
          piVar1 = (int *)((longlong)plVar16 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar16 + 8))(plVar16);
          }
        }
      }
      plVar16 = plStack_50;
      goto LAB_1400a6031;
    }
    local_a0 = 0;
    local_a8 = 0xff000000;
    local_b0 = &local_68;
    local_b8 = 0;
    local_c0 = DAT_1404066d4;
    local_c8 = 0;
    local_d0 = 0;
    local_d8 = 0;
    local_e0 = 0;
    local_e8 = 2;
    plVar13 = (longlong *)
              FUN_1400c5250(*(undefined8 *)(*(longlong *)(local_78 + 0x68) + 0xe8),&local_88,7,0);
    plVar18 = plStack_50;
    local_58 = *plVar13;
    plVar16 = (longlong *)plVar13[1];
    *plVar13 = 0;
    plVar13[1] = 0;
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar13 = plStack_50 + 1;
      lVar19 = *plVar13;
      *(int *)plVar13 = (int)*plVar13 + -1;
      UNLOCK();
      if ((int)lVar19 == 1) {
        puVar4 = (undefined8 *)*plStack_50;
        plStack_50 = plVar16;
        (*(code *)*puVar4)(plVar18);
        LOCK();
        piVar1 = (int *)((longlong)plVar18 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        plVar16 = plStack_50;
        if (iVar3 == 1) {
          (**(code **)(*plVar18 + 8))(plVar18);
          plVar16 = plStack_50;
        }
      }
    }
    plStack_50 = plVar16;
    plVar16 = plStack_80;
    if (plStack_80 != (longlong *)0x0) {
      LOCK();
      plVar18 = plStack_80 + 1;
      lVar19 = *plVar18;
      *(int *)plVar18 = (int)*plVar18 + -1;
      UNLOCK();
      if ((int)lVar19 == 1) {
        (**(code **)*plStack_80)(plStack_80);
        LOCK();
        piVar1 = (int *)((longlong)plVar16 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar16 + 8))(plVar16);
        }
      }
    }
    plVar16 = plStack_50;
    if (local_58 != 0) goto LAB_1400a6449;
    if (plStack_50 != (longlong *)0x0) {
      LOCK();
      plVar18 = plStack_50 + 1;
      lVar22 = *plVar18;
      *(int *)plVar18 = (int)*plVar18 + -1;
      UNLOCK();
      if ((int)lVar22 == 1) {
        (**(code **)*plStack_50)(plStack_50);
        LOCK();
        piVar1 = (int *)((longlong)plVar16 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar16 + 8))(plVar16);
        }
      }
    }
    uVar20 = 0;
    plVar18 = plStack_40;
  }
  plVar16 = plStack_60;
LAB_1400a65fd:
  if (plVar16 != (longlong *)0x0) {
    LOCK();
    plVar13 = plVar16 + 1;
    lVar22 = *plVar13;
    *(int *)plVar13 = (int)*plVar13 + -1;
    UNLOCK();
    if ((int)lVar22 == 1) {
      (**(code **)*plVar16)(plVar16);
      LOCK();
      piVar1 = (int *)((longlong)plVar16 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar16 + 8))(plVar16);
      }
    }
  }
  if (plVar18 != (longlong *)0x0) {
    LOCK();
    plVar16 = plVar18 + 1;
    lVar22 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar22 == 1) {
      (**(code **)*plVar18)(plVar18);
      LOCK();
      piVar1 = (int *)((longlong)plVar18 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar18 + 8))(plVar18);
      }
    }
  }
  return uVar20;
}


=== FUN_1400a5530 1400a5530

bool FUN_1400a5530(undefined8 param_1,undefined8 param_2,char *param_3)

{
  if ((DAT_1404066cc == 0x8016) && (*param_3 != '\0')) {
    return *(int *)(param_3 + 0x48) == 1;
  }
  return false;
}


=== FUN_1400a5550 1400a5550

ulonglong FUN_1400a5550(longlong param_1,undefined8 param_2,undefined8 param_3)

{
  int *piVar1;
  uint *puVar2;
  uint uVar3;
  longlong *plVar4;
  longlong lVar5;
  int iVar6;
  longlong *in_RAX;
  ulonglong uVar7;
  int iVar8;
  longlong *plVar9;
  undefined8 uVar10;
  bool bVar11;
  int iStackX_1c;
  uint in_stack_ffffffffffffffb8;
  undefined8 local_38;
  longlong *local_30;
  int local_28;
  int local_24;
  
  if (*(longlong *)(param_1 + 0x80) == 0) {
    uVar10 = 0;
    in_stack_ffffffffffffffb8 = 0;
    in_RAX = (longlong *)
             FUN_1402cebe8(*(undefined8 *)(param_1 + 0x58),0,&ChuniChartObject::RTTI_Type_Descriptor
                           ,&ChuniNote::RTTI_Type_Descriptor,0);
    if (in_RAX == (longlong *)0x0) {
      in_RAX = (longlong *)0x0;
    }
    else {
      if (*(longlong *)(param_1 + 0x60) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x60) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      uVar10 = *(undefined8 *)(param_1 + 0x60);
    }
    *(longlong **)(param_1 + 0x80) = in_RAX;
    plVar4 = *(longlong **)(param_1 + 0x88);
    *(undefined8 *)(param_1 + 0x88) = uVar10;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      puVar2 = (uint *)(plVar4 + 1);
      uVar3 = *puVar2;
      in_RAX = (longlong *)(ulonglong)uVar3;
      *puVar2 = *puVar2 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        puVar2 = (uint *)((longlong)plVar4 + 0xc);
        uVar3 = *puVar2;
        in_RAX = (longlong *)(ulonglong)uVar3;
        *puVar2 = *puVar2 - 1;
        UNLOCK();
        if (uVar3 == 1) {
          in_RAX = (longlong *)(**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
  }
  lVar5 = *(longlong *)(param_1 + 0x80);
  if (lVar5 == 0) {
LAB_1400a5752:
    uVar7 = (ulonglong)in_RAX & 0xffffffffffffff00;
  }
  else {
    bVar11 = *(int *)(lVar5 + 0x24) == 7;
    *(bool *)(param_1 + 0x78) = bVar11;
    if (bVar11) {
      plVar4 = *(longlong **)(lVar5 + 0x60);
      in_RAX = *(longlong **)(lVar5 + 0x58);
      for (plVar9 = in_RAX;
          (plVar9 != plVar4 && ((*(int *)(*plVar9 + 0x24) != 8 || (*(int *)(*plVar9 + 0x28) != 1))))
          ; plVar9 = plVar9 + 2) {
      }
      if (plVar9 != plVar4) goto LAB_1400a5752;
      if (in_RAX != plVar4) {
        do {
          if ((*(int *)(*in_RAX + 0x24) == 9) && (*(int *)(*in_RAX + 0x28) == 1)) break;
          in_RAX = in_RAX + 2;
        } while (in_RAX != plVar4);
        if (in_RAX != plVar4) goto LAB_1400a5752;
      }
    }
    lVar5 = *(longlong *)(param_1 + 0x68);
    if (*(longlong *)(param_1 + 0x88) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x88) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_38 = *(undefined8 *)(param_1 + 0x80);
    local_30 = *(longlong **)(param_1 + 0x88);
    FUN_14000f570(lVar5 + 0x108,&local_28,&local_38,0,in_stack_ffffffffffffffb8 & 0xffffff00);
    plVar4 = local_30;
    if (local_30 != (longlong *)0x0) {
      LOCK();
      plVar9 = local_30 + 1;
      lVar5 = *plVar9;
      *(int *)plVar9 = (int)*plVar9 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_30)(local_30);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar6 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar6 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    iVar8 = (int)((float)(int)param_3 * *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8));
    *(int *)(param_1 + 0x98) = iVar8;
    iStackX_1c = (int)((ulonglong)param_3 >> 0x20);
    iVar6 = (int)((float)iStackX_1c * *(float *)(*(longlong *)(param_1 + 0x68) + 0x3d8));
    *(int *)(param_1 + 0x9c) = iVar6;
    *(int *)(param_1 + 0x90) = iVar8 - local_28;
    iVar6 = iVar6 - local_24;
    *(int *)(param_1 + 0x94) = iVar6;
    uVar7 = CONCAT71((uint7)(uint3)((uint)iVar6 >> 8),1);
  }
  return uVar7;
}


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


=== FUN_1400a5a50 1400a5a50

undefined8 FUN_1400a5a50(longlong param_1,undefined8 param_2,longlong param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  undefined8 uVar5;
  longlong *plVar6;
  
  uVar5 = 0;
  if (*(longlong *)(param_1 + 0x80) == 0) {
    if (*(int *)(param_3 + 0x48) != 1) {
      return 0;
    }
    lVar4 = FUN_1402cebe8(*(undefined8 *)(param_3 + 0x50),0,&ChuniChartObject::RTTI_Type_Descriptor,
                          &ChuniNote::RTTI_Type_Descriptor,0);
    if (lVar4 == 0) {
      plVar6 = (longlong *)0x0;
      lVar4 = 0;
    }
    else {
      if (*(longlong *)(param_3 + 0x58) != 0) {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_3 + 0x58) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar6 = *(longlong **)(param_3 + 0x58);
    }
  }
  else {
    if (*(longlong *)(param_1 + 0x88) != 0) {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x88) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar6 = *(longlong **)(param_1 + 0x88);
    lVar4 = *(longlong *)(param_1 + 0x80);
  }
  if ((lVar4 != 0) &&
     ((((iVar3 = *(int *)(lVar4 + 0x24), iVar3 == 5 && (*(int *)(lVar4 + 0x28) != 1)) ||
       (iVar3 == 8)) || (uVar5 = 0x7f86, iVar3 == 0xb)))) {
    uVar5 = 0x7f85;
  }
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar6 + 1;
    lVar4 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  return uVar5;
}


