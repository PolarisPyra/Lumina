=== FUN_1400c5250 1400c5250

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong *
FUN_1400c5250(longlong param_1,longlong *param_2,uint param_3,int param_4,undefined4 param_5,
             undefined8 param_6,uint param_7,int param_8,undefined4 param_9,undefined4 param_10,
             int param_11,longlong *param_12,int param_13,undefined4 param_14)

{
  int *piVar1;
  char cVar2;
  longlong lVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined8 uVar6;
  uint uVar7;
  bool bVar8;
  longlong lVar9;
  longlong *plVar10;
  longlong *plVar11;
  longlong *plVar12;
  int iVar13;
  int iVar14;
  int iVar15;
  uint uVar16;
  undefined1 auStack_c8 [32];
  longlong *local_a8;
  longlong *local_a0;
  longlong local_98;
  undefined8 *local_90;
  undefined8 *puStack_88;
  undefined8 local_80;
  longlong local_70;
  longlong *plStack_68;
  longlong local_60;
  longlong *plStack_58;
  longlong *local_50;
  longlong *plStack_48;
  ulonglong local_40;
  
  local_40 = DAT_1403f19c0 ^ (ulonglong)auStack_c8;
  if (param_4 - 5U < 2) {
    *param_2 = 0;
    param_2[1] = 0;
    return param_2;
  }
  local_70 = 0;
  plStack_68 = (longlong *)0x0;
  local_a8 = param_2;
  local_98 = param_1;
  FUN_14004cee0(&local_70);
  plVar11 = plStack_68;
  lVar4 = local_70;
  local_60 = 0;
  plStack_58 = (longlong *)0x0;
  cVar2 = *(char *)(*(longlong *)(param_1 + 0x180) + 0xc);
  uVar16 = -(uint)(cVar2 != '\0') & 0xfffffff0;
  iVar15 = 0x20;
  if (cVar2 == '\0') {
    iVar15 = 0x10;
  }
  bVar8 = false;
  *(uint *)(local_70 + 0x24) = param_3;
  *(int *)(local_70 + 0x28) = param_4;
  *(undefined4 *)(local_70 + 0x2c) = param_5;
  *(undefined4 *)(local_70 + 0x30) = 0;
  iVar13 = 1;
  if (1 < param_8) {
    iVar13 = param_8;
  }
  iVar14 = 0x10;
  if (iVar13 < 0x10) {
    iVar14 = iVar13;
  }
  *(int *)(local_70 + 0x3c) = iVar14;
  if ((int)uVar16 < (int)param_7) {
    uVar16 = param_7;
  }
  uVar7 = iVar15 - iVar14;
  if ((int)uVar16 < iVar15 - iVar14) {
    uVar7 = uVar16;
  }
  *(uint *)(local_70 + 0x38) = uVar7;
  *(undefined4 *)(local_70 + 0x4c) = param_9;
  if (param_13 == -0x1000000) {
    param_13 = 0x50;
  }
  *(int *)(local_70 + 0x40) = param_13;
  *(undefined4 *)(local_70 + 0x50) = param_10;
  *(undefined4 *)(local_70 + 0x44) = param_14;
  iVar15 = *(int *)(local_70 + 0x24);
  if (iVar15 == 7) {
LAB_1400c5393:
    lVar3 = *param_12;
    if (lVar3 != 0) {
      if (iVar15 == 7) {
        for (plVar12 = *(longlong **)(lVar3 + 0x58); plVar12 != *(longlong **)(lVar3 + 0x60);
            plVar12 = plVar12 + 2) {
          if (*(int *)(*plVar12 + 0x24) == 7) goto LAB_1400c552d;
        }
        if ((3 < *(int *)(lVar3 + 0x24) - 1U) &&
           ((1 < *(int *)(lVar3 + 0x24) - 5U || (1 < *(int *)(lVar3 + 0x28) - 5U))))
        goto LAB_1400c552d;
      }
      if (param_3 - 8 < 2) {
        plVar12 = *(longlong **)(lVar3 + 0x60);
        plVar10 = *(longlong **)(lVar3 + 0x58);
        if (plVar10 != plVar12) {
          do {
            if ((*(int *)(*plVar10 + 0x24) == 8) && (*(int *)(*plVar10 + 0x28) == 1)) break;
            plVar10 = plVar10 + 2;
          } while (plVar10 != plVar12);
          if (plVar10 != plVar12) goto LAB_1400c552d;
        }
        for (plVar10 = *(longlong **)(*param_12 + 0x58);
            (plVar10 != plVar12 &&
            ((*(int *)(*plVar10 + 0x24) != 9 || (*(int *)(*plVar10 + 0x28) != 1))));
            plVar10 = plVar10 + 2) {
        }
        if (plVar10 != *(longlong **)(*param_12 + 0x60)) goto LAB_1400c552d;
      }
      if ((0xc < param_3) || ((0x1760U >> (param_3 & 0x1f) & 1) == 0)) {
LAB_1400c5498:
        if (param_3 == 0xc) {
LAB_1400c549d:
          if (param_4 != 1) {
            lVar3 = *param_12;
            iVar15 = *(int *)(local_70 + 0x4c);
            if ((iVar15 <= *(int *)(lVar3 + 0x4c)) ||
               (*(int *)((*(longlong **)(lVar3 + 0x60))[-2] + 0x4c) <= iVar15)) {
              *param_2 = 0;
              param_2[1] = 0;
              if (plStack_68 == (longlong *)0x0) {
                return param_2;
              }
              LOCK();
              plVar12 = plStack_68 + 1;
              lVar4 = *plVar12;
              *(int *)plVar12 = (int)*plVar12 + -1;
              UNLOCK();
              if ((int)lVar4 != 1) {
                return param_2;
              }
              (**(code **)*plStack_68)(plStack_68);
              LOCK();
              piVar1 = (int *)((longlong)plVar11 + 0xc);
              iVar15 = *piVar1;
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (iVar15 == 1) {
                (**(code **)(*plVar11 + 8))(plVar11);
                return param_2;
              }
              return param_2;
            }
            for (plVar11 = *(longlong **)(lVar3 + 0x58); plVar11 != *(longlong **)(lVar3 + 0x60);
                plVar11 = plVar11 + 2) {
              if (*(int *)(*plVar11 + 0x4c) == iVar15) goto LAB_1400c552d;
            }
          }
        }
        if ((param_3 - 7 < 2) || ((param_3 == 9 && (param_4 == 1)))) {
          *(undefined4 *)(local_70 + 0x38) = *(undefined4 *)(*param_12 + 0x38);
          *(undefined4 *)(local_70 + 0x3c) = *(undefined4 *)(*param_12 + 0x3c);
        }
        if ((param_3 == 7) || (((param_3 == 8 || (param_3 == 9)) && (param_4 == 1)))) {
          *(undefined4 *)(local_70 + 0x4c) = *(undefined4 *)(*param_12 + 0x4c);
          *(undefined4 *)(local_70 + 0x50) = *(undefined4 *)(*param_12 + 0x50);
        }
        if ((param_3 == 8) && (param_4 != 1)) {
          *(undefined4 *)(local_70 + 0x40) = *(undefined4 *)(*param_12 + 0x40);
        }
        bVar8 = true;
        goto LAB_1400c55fd;
      }
      if ((param_4 == 1) ||
         ((lVar3 = *param_12, param_3 == *(uint *)(lVar3 + 0x24) &&
          ((*(longlong *)(lVar3 + 0x60) - *(longlong *)(lVar3 + 0x58) & 0xfffffffffffffff0U) != 0)))
         ) {
        if ((param_3 == 7) || (((int)param_3 < 5 || (10 < (int)param_3)))) goto LAB_1400c5498;
        goto LAB_1400c549d;
      }
    }
LAB_1400c552d:
    *param_2 = 0;
    param_2[1] = 0;
    plVar11 = plStack_68;
  }
  else {
    if (iVar15 == 6) {
joined_r0x0001400c538d:
      if (param_4 != 1) goto LAB_1400c5393;
    }
    else {
      if (iVar15 - 8U < 2) goto LAB_1400c5393;
      if (iVar15 == 10) goto joined_r0x0001400c538d;
    }
LAB_1400c55fd:
    lVar3 = *(longlong *)(param_1 + 0x180);
    piVar1 = (int *)(lVar3 + 0x418);
    *piVar1 = *piVar1 + 1;
    *(undefined4 *)(local_70 + 0x20) = *(undefined4 *)(lVar3 + 0x418);
    if (((*(uint *)(local_70 + 0x24) < 0xd) &&
        ((0x1760U >> (*(uint *)(local_70 + 0x24) & 0x1f) & 1) != 0)) &&
       (*(int *)(local_70 + 0x28) == 1)) {
      plVar11 = (longlong *)FUN_14004cee0(&local_50);
      lVar3 = *plVar11;
      plStack_58 = (longlong *)plVar11[1];
      *plVar11 = 0;
      plVar11[1] = 0;
      local_60 = lVar3;
      if (plStack_48 != (longlong *)0x0) {
        LOCK();
        plVar11 = plStack_48 + 1;
        lVar9 = *plVar11;
        *(int *)plVar11 = (int)*plVar11 + -1;
        UNLOCK();
        if ((int)lVar9 == 1) {
          (**(code **)*plStack_48)(plStack_48);
          LOCK();
          piVar1 = (int *)((longlong)plStack_48 + 0xc);
          iVar15 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar15 == 1) {
            (**(code **)(*plStack_48 + 8))(plStack_48);
          }
        }
      }
      param_1 = local_98;
      *(undefined4 *)(lVar3 + 0x24) = *(undefined4 *)(lVar4 + 0x24);
      *(undefined4 *)(lVar3 + 0x28) = *(undefined4 *)(lVar4 + 0x28);
      *(undefined4 *)(lVar3 + 0x2c) = *(undefined4 *)(lVar4 + 0x2c);
      *(undefined4 *)(lVar3 + 0x30) = *(undefined4 *)(lVar4 + 0x30);
      *(undefined4 *)(lVar3 + 0x34) = *(undefined4 *)(lVar4 + 0x34);
      *(undefined4 *)(lVar3 + 0x38) = *(undefined4 *)(lVar4 + 0x38);
      *(undefined4 *)(lVar3 + 0x3c) = *(undefined4 *)(lVar4 + 0x3c);
      *(undefined4 *)(lVar3 + 0x40) = *(undefined4 *)(lVar4 + 0x40);
      *(undefined4 *)(lVar3 + 0x4c) = *(undefined4 *)(lVar4 + 0x4c);
      *(undefined4 *)(lVar3 + 0x50) = *(undefined4 *)(lVar4 + 0x50);
      *(undefined4 *)(lVar3 + 0x44) = *(undefined4 *)(lVar4 + 0x44);
      lVar9 = *(longlong *)(local_98 + 0x180);
      piVar1 = (int *)(lVar9 + 0x418);
      *piVar1 = *piVar1 + 1;
      *(undefined4 *)(lVar3 + 0x20) = *(undefined4 *)(lVar9 + 0x418);
      *(undefined4 *)(lVar3 + 0x28) = 5;
      *(int *)(lVar3 + 0x4c) = *(int *)(lVar3 + 0x4c) + param_11;
      *(undefined4 *)(lVar3 + 0x50) = param_10;
      FUN_140047610(lVar4,&local_60);
    }
    if (bVar8) {
      FUN_140047610(*param_12,&local_70);
    }
    else {
      lVar3 = *(longlong *)(param_1 + 0x180);
      *(undefined8 *)(lVar4 + 0x70) = 0;
      plVar11 = *(longlong **)(lVar4 + 0x78);
      *(undefined8 *)(lVar4 + 0x78) = 0;
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        piVar1 = (int *)((longlong)plVar11 + 0xc);
        iVar15 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar15 == 1) {
          (**(code **)(*plVar11 + 8))();
        }
      }
      plVar11 = *(longlong **)(lVar3 + 0x330);
      if (plVar11 == *(longlong **)(lVar3 + 0x338)) {
        FUN_1400207a0(lVar3 + 0x328,plVar11,&local_70);
      }
      else {
        *plVar11 = 0;
        plVar11[1] = 0;
        if (plStack_68 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_68 + 1) = (int)plStack_68[1] + 1;
          UNLOCK();
        }
        *plVar11 = lVar4;
        plVar11[1] = (longlong)plStack_68;
        *(longlong *)(lVar3 + 0x330) = *(longlong *)(lVar3 + 0x330) + 0x10;
      }
    }
    local_a8 = (longlong *)FUN_1400f3188(0x40);
    if (local_a8 == (longlong *)0x0) {
      plVar11 = (longlong *)0x0;
    }
    else {
      *local_a8 = 0;
      local_a8[1] = 0;
      *(undefined4 *)(local_a8 + 1) = 1;
      *(undefined4 *)((longlong)local_a8 + 0xc) = 1;
      *local_a8 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
      local_a8[2] = 0;
      local_a8[3] = 0;
      local_a8[4] = 0;
      local_a8[5] = 0;
      local_a8[6] = 0;
      local_a8[7] = 0;
      *(undefined1 *)(local_a8 + 3) = 0;
      local_a8[2] = (longlong)UndoActionNoteInsert::vftable;
      local_a8[4] = 0;
      local_a8[5] = 0;
      local_a8[6] = 0;
      local_a8[7] = 0;
      plVar11 = local_a8;
    }
    plVar12 = plVar11 + 2;
    local_50 = plVar12;
    plStack_48 = plVar11;
    FUN_1400f01f0(plVar12,&local_70);
    lVar3 = local_98;
    lVar4 = *(longlong *)(local_98 + 400);
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
      UNLOCK();
    }
    local_a8 = plVar12;
    local_a0 = plVar11;
    if (((plVar12 != (longlong *)0x0) && (0 < *(int *)(lVar4 + 0x10))) && ((char)plVar11[3] == '\0')
       ) {
      *(undefined1 *)(plVar11 + 3) = 1;
      puVar5 = *(undefined8 **)(lVar4 + 0x30);
      if (puVar5 == *(undefined8 **)(lVar4 + 0x38)) {
        FUN_140020c00(lVar4 + 0x28,puVar5,&local_a8);
      }
      else {
        *puVar5 = 0;
        puVar5[1] = 0;
        if (plVar11 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
          UNLOCK();
        }
        *puVar5 = plVar12;
        puVar5[1] = plVar11;
        *(longlong *)(lVar4 + 0x30) = *(longlong *)(lVar4 + 0x30) + 0x10;
      }
    }
    plVar12 = local_a0;
    if (local_a0 != (longlong *)0x0) {
      LOCK();
      plVar10 = local_a0 + 1;
      lVar4 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*local_a0)(local_a0);
        LOCK();
        piVar1 = (int *)((longlong)plVar12 + 0xc);
        iVar15 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar15 == 1) {
          (**(code **)(*plVar12 + 8))(plVar12);
        }
      }
    }
    uVar6 = *(undefined8 *)(lVar3 + 0x180);
    FUN_140047d60(local_70,&local_a8);
    local_90 = (undefined8 *)0x0;
    puStack_88 = (undefined8 *)0x0;
    local_80 = 0;
    FUN_1400adcc0(&local_90,1);
    *local_90 = 0;
    local_90[1] = 0;
    if (local_a0 != (longlong *)0x0) {
      LOCK();
      *(int *)(local_a0 + 1) = (int)local_a0[1] + 1;
      UNLOCK();
    }
    *local_90 = local_a8;
    local_90[1] = local_a0;
    puStack_88 = local_90 + 2;
    FUN_140048f50(uVar6,&local_90);
    FUN_1400201d0(&local_90);
    _eh_vector_destructor_iterator_(&local_a8,0x10,1,FUN_1400048c0);
    plVar12 = &local_60;
    if (local_60 == 0) {
      plVar12 = &local_70;
    }
    *param_2 = 0;
    param_2[1] = 0;
    lVar4 = plVar12[1];
    if (lVar4 != 0) {
      LOCK();
      *(int *)(lVar4 + 8) = *(int *)(lVar4 + 8) + 1;
      UNLOCK();
    }
    *param_2 = *plVar12;
    param_2[1] = lVar4;
    if (plVar11 != (longlong *)0x0) {
      LOCK();
      plVar12 = plVar11 + 1;
      lVar4 = *plVar12;
      *(int *)plVar12 = (int)*plVar12 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar11)(plVar11);
        LOCK();
        piVar1 = (int *)((longlong)plVar11 + 0xc);
        iVar15 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar15 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
    plVar12 = plStack_58;
    plVar11 = plStack_68;
    if (plStack_58 != (longlong *)0x0) {
      LOCK();
      plVar10 = plStack_58 + 1;
      lVar4 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plStack_58)(plStack_58);
        LOCK();
        piVar1 = (int *)((longlong)plVar12 + 0xc);
        iVar15 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        plVar11 = plStack_68;
        if (iVar15 == 1) {
          (**(code **)(*plVar12 + 8))(plVar12);
          plVar11 = plStack_68;
        }
      }
    }
  }
  if (plVar11 != (longlong *)0x0) {
    LOCK();
    plVar12 = plVar11 + 1;
    lVar4 = *plVar12;
    *(int *)plVar12 = (int)*plVar12 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      plStack_68 = plVar11;
      (**(code **)*plVar11)(plVar11);
      LOCK();
      piVar1 = (int *)((longlong)plVar11 + 0xc);
      iVar15 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar15 == 1) {
        (**(code **)(*plVar11 + 8))(plVar11);
      }
    }
  }
  return param_2;
}


=== FUN_1400c73c0 1400c73c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

ulonglong FUN_1400c73c0(longlong param_1,longlong *param_2,undefined4 param_3)

{
  uint *puVar1;
  int *piVar2;
  uint uVar3;
  int iVar4;
  longlong *plVar5;
  longlong lVar6;
  longlong *plVar7;
  ulonglong uVar8;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  undefined4 uStack_44;
  undefined4 uStack_40;
  undefined4 uStack_3c;
  undefined8 local_38;
  undefined8 uStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_38 = 0;
  uStack_30 = (longlong *)0x0;
  FUN_1400ad070(param_1 + 0x218,&local_38,*(undefined4 *)(*param_2 + 0x20));
  lVar6 = local_38;
  FUN_1400eff70(local_38,param_2);
  *(undefined4 *)(*param_2 + 0x2c) = param_3;
  FUN_1400f00e0(lVar6,param_2);
  plVar7 = uStack_30;
  uVar8 = *(ulonglong *)(param_1 + 400);
  if (uStack_30 != (longlong *)0x0) {
    LOCK();
    *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
    UNLOCK();
  }
  local_48 = (undefined4)local_38;
  uStack_44 = local_38._4_4_;
  uStack_40 = (undefined4)uStack_30;
  uStack_3c = uStack_30._4_4_;
  if (((lVar6 != 0) && (0 < *(int *)(uVar8 + 0x10))) && (*(char *)(lVar6 + 8) == '\0')) {
    *(undefined1 *)(lVar6 + 8) = 1;
    plVar5 = *(longlong **)(uVar8 + 0x30);
    if (plVar5 == *(longlong **)(uVar8 + 0x38)) {
      uVar8 = FUN_140020c00(uVar8 + 0x28,plVar5,&local_48);
    }
    else {
      *plVar5 = 0;
      plVar5[1] = 0;
      if (uStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(uStack_30 + 1) = (int)uStack_30[1] + 1;
        UNLOCK();
      }
      *plVar5 = lVar6;
      plVar5[1] = (longlong)uStack_30;
      *(longlong *)(uVar8 + 0x30) = *(longlong *)(uVar8 + 0x30) + 0x10;
    }
  }
  plVar5 = (longlong *)CONCAT44(uStack_3c,uStack_40);
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar5 + 1);
    uVar3 = *puVar1;
    uVar8 = (ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      puVar1 = (uint *)((longlong)plVar5 + 0xc);
      uVar3 = *puVar1;
      uVar8 = (ulonglong)uVar3;
      *puVar1 = *puVar1 - 1;
      UNLOCK();
      if (uVar3 == 1) {
        uVar8 = (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    puVar1 = (uint *)(plVar7 + 1);
    uVar3 = *puVar1;
    uVar8 = (ulonglong)uVar3;
    *puVar1 = *puVar1 - 1;
    UNLOCK();
    if (uVar3 == 1) {
      uVar8 = (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar4 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar4 == 1) {
        uVar8 = (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return uVar8 & 0xffffffffffffff00;
}


=== FUN_1400c48d0 1400c48d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */
/* WARNING: Type propagation algorithm not settling */

undefined8
FUN_1400c48d0(longlong param_1,longlong *param_2,int param_3,int param_4,int param_5,int param_6,
             char param_7)

{
  longlong lVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  undefined8 uVar6;
  longlong *plVar7;
  int iVar8;
  char cVar9;
  int iVar10;
  ulonglong uVar11;
  longlong *plVar12;
  longlong lVar13;
  int iVar14;
  longlong *plVar15;
  longlong *plVar16;
  int iVar17;
  int iVar18;
  bool bVar19;
  undefined1 auStack_f8 [32];
  int local_d8;
  int local_d0;
  int local_c8;
  undefined1 local_c4;
  longlong *local_c0;
  int local_b8;
  longlong local_b0;
  longlong local_a8;
  uint local_a0;
  longlong *local_98;
  longlong *plStack_90;
  undefined8 local_88;
  longlong local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  ulonglong local_58;
  
  local_58 = DAT_1403f19c0 ^ (ulonglong)auStack_f8;
  lVar4 = *param_2;
  if ((lVar4 == 0) || (*(int *)(lVar4 + 0x24) == 7)) {
    return 0;
  }
  local_78 = 0;
  plStack_70 = (longlong *)0x0;
  lVar5 = *(longlong *)(lVar4 + 0x78);
  if (lVar5 != 0) {
    iVar18 = *(int *)(lVar5 + 8);
    do {
      if (iVar18 == 0) goto LAB_1400c495a;
      LOCK();
      iVar17 = *(int *)(lVar5 + 8);
      bVar19 = iVar18 == iVar17;
      if (bVar19) {
        *(int *)(lVar5 + 8) = iVar18 + 1;
      }
      else {
        iVar18 = iVar17;
      }
      UNLOCK();
    } while (!bVar19);
    local_78 = *(longlong *)(lVar4 + 0x70);
    plStack_70 = *(longlong **)(lVar4 + 0x78);
  }
LAB_1400c495a:
  plVar7 = plStack_70;
  lVar4 = local_78;
  cVar9 = *(char *)(*(longlong *)(param_1 + 0x180) + 0xc);
  local_a0 = -(uint)(cVar9 != '\0') & 0xfffffff0;
  local_b8 = 0x20;
  if (cVar9 == '\0') {
    local_b8 = 0x10;
  }
  iVar14 = 0;
  iVar17 = 0;
  iVar18 = 0;
  local_c8 = 0;
  if (param_4 != -0x1000000) {
    iVar14 = param_4 - *(int *)(*param_2 + 0x4c);
  }
  if (param_3 != -0x1000000) {
    iVar17 = param_3 - *(int *)(*param_2 + 0x38);
  }
  if (param_5 != -0x1000000) {
    iVar18 = param_5 - *(int *)(*param_2 + 0x3c);
  }
  if (param_6 != -0x1000000) {
    local_c8 = param_6 - *(int *)(*param_2 + 0x40);
  }
  lVar5 = *param_2;
  iVar10 = *(int *)(lVar5 + 0x24);
  if ((((iVar10 - 1U < 7) && (local_c8 = 0, iVar10 == 5)) || (iVar10 == 8)) &&
     (*(int *)(lVar5 + 0x28) != 1)) {
    iVar17 = 0;
    iVar18 = 0;
    local_c8 = 0;
  }
  iVar10 = *(int *)(lVar5 + 0x24);
  local_c0 = param_2;
  local_b0 = param_1;
  if (iVar10 == 8) {
    iVar3 = *(int *)(lVar5 + 0x28);
joined_r0x0001400c4a58:
    if (iVar3 == 1) {
      iVar14 = 0;
      iVar17 = 0;
      iVar18 = 0;
      goto LAB_1400c4a63;
    }
  }
  else {
    if (iVar10 == 9) {
      iVar3 = *(int *)(lVar5 + 0x28);
      goto joined_r0x0001400c4a58;
    }
LAB_1400c4a63:
    if ((((iVar10 != 5) && (iVar10 != 6)) && ((iVar10 != 8 && ((iVar10 != 9 && (iVar10 != 10))))))
       && (iVar10 != 0xc)) goto LAB_1400c4b88;
  }
  if (local_78 != 0) {
    if (*(int *)(lVar5 + 0x28) - 5U < 2) {
      lVar5 = *(longlong *)(local_78 + 0x58);
      uVar11 = *(longlong *)(local_78 + 0x60) - lVar5 >> 4;
      if (uVar11 < 2) {
        if (plStack_70 != (longlong *)0x0) {
          LOCK();
          *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
          UNLOCK();
        }
        lVar13 = local_78;
        plVar12 = plStack_70;
      }
      else {
        lVar1 = uVar11 - 2;
        lVar13 = *(longlong *)(lVar5 + 8 + lVar1 * 0x10);
        if (lVar13 != 0) {
          LOCK();
          piVar2 = (int *)(lVar13 + 8);
          *piVar2 = *piVar2 + 1;
          UNLOCK();
        }
        lVar13 = *(longlong *)(lVar5 + lVar1 * 0x10);
        plVar12 = *(longlong **)(lVar5 + 8 + lVar1 * 0x10);
      }
      iVar10 = *(int *)(*param_2 + 0x4c) + iVar14;
      if ((iVar10 <= *(int *)(local_78 + 0x4c)) || (iVar10 <= *(int *)(lVar13 + 0x4c))) {
        iVar14 = 0;
      }
      if (plVar12 != (longlong *)0x0) {
        LOCK();
        plVar15 = plVar12 + 1;
        lVar5 = *plVar15;
        *(int *)plVar15 = (int)*plVar15 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar12)(plVar12);
          LOCK();
          piVar2 = (int *)((longlong)plVar12 + 0xc);
          iVar10 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar10 == 1) {
            (**(code **)(*plVar12 + 8))(plVar12);
          }
        }
      }
    }
    else {
      iVar10 = *(int *)(lVar5 + 0x4c) + iVar14;
      if ((iVar10 <= *(int *)(local_78 + 0x4c)) ||
         (*(int *)(*(longlong *)(*(longlong *)(local_78 + 0x60) + -0x10) + 0x4c) <= iVar10)) {
        iVar14 = 0;
      }
      plVar12 = *(longlong **)(local_78 + 0x58);
      if (plVar12 != *(longlong **)(local_78 + 0x60)) {
        do {
          if (*(int *)(*plVar12 + 0x4c) == *(int *)(lVar5 + 0x4c) + iVar14) {
            iVar14 = 0;
            break;
          }
          plVar12 = plVar12 + 2;
        } while (plVar12 != *(longlong **)(local_78 + 0x60));
      }
    }
  }
LAB_1400c4b88:
  plVar12 = local_c0;
  iVar10 = 0;
  lVar5 = *local_c0;
  if ((((*(int *)(lVar5 + 0x38) + iVar17 < (int)local_a0) ||
       (0xf < (uint)(*(int *)(lVar5 + 0x3c) + -1 + iVar18))) ||
      (local_b8 < *(int *)(lVar5 + 0x3c) + *(int *)(lVar5 + 0x38) + iVar18 + iVar17)) ||
     ((*(int *)(lVar5 + 0x24) - 8U < 3 && (0x168 < (uint)(*(int *)(lVar5 + 0x40) + local_c8))))) {
    iVar17 = 0;
    iVar18 = 0;
    local_c8 = 0;
  }
  if (param_7 == '\0') {
    uVar11 = (ulonglong)(uint)(*(int *)(lVar5 + 0x4c) + iVar14);
    if (lVar5 == 0) {
LAB_1400c4c67:
      iVar14 = 0;
    }
    else {
      plVar15 = *(longlong **)(lVar5 + 0x58);
      plVar16 = *(longlong **)(lVar5 + 0x60);
      if (plVar15 != plVar16) {
        do {
          if ((*(int *)(*plVar15 + 0x4c) <= (int)uVar11) ||
             (cVar9 = FUN_1400c4ff0(local_b0,plVar15,uVar11 & 0xffffffff), cVar9 == '\0'))
          goto LAB_1400c4c67;
          plVar15 = plVar15 + 2;
        } while (plVar15 != plVar16);
      }
    }
  }
  else {
    local_d8 = local_c8;
    cVar9 = FUN_1400c4ef0(local_b0,local_c0,iVar17,iVar18);
    iVar3 = iVar10;
    iVar8 = iVar10;
    if (cVar9 != '\0') {
      iVar10 = local_c8;
      iVar3 = iVar18;
      iVar8 = iVar17;
    }
    iVar17 = iVar8;
    iVar18 = iVar3;
    local_c8 = iVar10;
  }
  local_68 = (longlong *)0x0;
  plStack_60 = (longlong *)0x0;
  FUN_1400ad070(local_b0 + 0x218,&local_68,*(undefined4 *)(*plVar12 + 0x20));
  plVar15 = local_68;
  FUN_1400eff70(local_68,plVar12);
  *(int *)(*plVar12 + 0x38) = *(int *)(*plVar12 + 0x38) + iVar17;
  *(int *)(*plVar12 + 0x4c) = *(int *)(*plVar12 + 0x4c) + iVar14;
  *(int *)(*plVar12 + 0x3c) = *(int *)(*plVar12 + 0x3c) + iVar18;
  *(int *)(*plVar12 + 0x40) = *(int *)(*plVar12 + 0x40) + local_c8;
  FUN_1400f00e0(plVar15,plVar12);
  plVar12 = plStack_60;
  lVar5 = *(longlong *)(local_b0 + 400);
  if (plStack_60 != (longlong *)0x0) {
    LOCK();
    *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
    UNLOCK();
  }
  local_98 = local_68;
  plStack_90 = plStack_60;
  if (((plVar15 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar15[1] == '\0'))
  {
    *(undefined1 *)(plVar15 + 1) = 1;
    plVar16 = *(longlong **)(lVar5 + 0x30);
    if (plVar16 == *(longlong **)(lVar5 + 0x38)) {
      FUN_140020c00(lVar5 + 0x28,plVar16,&local_98);
    }
    else {
      *plVar16 = 0;
      plVar16[1] = 0;
      if (plStack_60 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_60 + 1) = (int)plStack_60[1] + 1;
        UNLOCK();
      }
      *plVar16 = (longlong)plVar15;
      plVar16[1] = (longlong)plStack_60;
      *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
    }
  }
  plVar15 = plStack_90;
  if (plStack_90 != (longlong *)0x0) {
    LOCK();
    plVar16 = plStack_90 + 1;
    lVar5 = *plVar16;
    *(int *)plVar16 = (int)*plVar16 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plStack_90)(plStack_90);
      LOCK();
      piVar2 = (int *)((longlong)plVar15 + 0xc);
      iVar10 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar10 == 1) {
        (**(code **)(*plVar15 + 8))(plVar15);
      }
    }
  }
  lVar5 = local_b0;
  plVar15 = local_c0;
  if (param_7 != '\0') {
    local_d0 = local_c8;
    local_d8 = iVar18;
    FUN_1400c5060(local_b0,local_c0,iVar17,iVar14);
  }
  if (lVar4 != 0) {
    FUN_14004d120(*(longlong *)(lVar4 + 0x58),*(longlong *)(lVar4 + 0x60),
                  *(longlong *)(lVar4 + 0x60) - *(longlong *)(lVar4 + 0x58) >> 4,local_c4);
  }
  uVar6 = *(undefined8 *)(lVar5 + 0x180);
  FUN_140047d60(*plVar15,&local_b0);
  local_98 = (longlong *)0x0;
  plStack_90 = (longlong *)0x0;
  local_88 = 0;
  FUN_1400adcc0(&local_98,1);
  *local_98 = 0;
  local_98[1] = 0;
  if (local_a8 != 0) {
    LOCK();
    *(int *)(local_a8 + 8) = *(int *)(local_a8 + 8) + 1;
    UNLOCK();
  }
  *local_98 = local_b0;
  local_98[1] = local_a8;
  plStack_90 = local_98 + 2;
  FUN_140048f50(uVar6,&local_98);
  FUN_1400201d0(&local_98);
  _eh_vector_destructor_iterator_(&local_b0,0x10,1,FUN_1400048c0);
  if (plVar12 != (longlong *)0x0) {
    LOCK();
    plVar15 = plVar12 + 1;
    lVar4 = *plVar15;
    *(int *)plVar15 = (int)*plVar15 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar12)(plVar12);
      LOCK();
      piVar2 = (int *)((longlong)plVar12 + 0xc);
      iVar18 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar18 == 1) {
        (**(code **)(*plVar12 + 8))(plVar12);
      }
    }
  }
  if (plVar7 != (longlong *)0x0) {
    LOCK();
    plVar12 = plVar7 + 1;
    lVar4 = *plVar12;
    *(int *)plVar12 = (int)*plVar12 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar7)(plVar7);
      LOCK();
      piVar2 = (int *)((longlong)plVar7 + 0xc);
      iVar18 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar18 == 1) {
        (**(code **)(*plVar7 + 8))(plVar7);
      }
    }
  }
  return 1;
}


